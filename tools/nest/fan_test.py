from lib import *
subprocess.run('echo start | wl-copy >/dev/null 2>&1',shell=True)
L=lambda: open(T+'/fake.log').read() if os.path.exists(T+'/fake.log') else ''
if os.path.exists(T+'/fake.log'): os.unlink(T+'/fake.log')
CL='XDG_CACHE_HOME=%s/rcache CLIPHIST_DB_PATH=%s/rcache/clip.db '%(T,T)
for s in ['oldest thing copied','a link: https://example.org/some/long/path?with=things&more=of-them','中文剪貼簿內容','fn main() { println!("hello"); }']: subprocess.run(CL+'cliphist store',shell=True,input=s.encode())
sh(CL+f'cliphist store < "{T}/g1.png"');subprocess.run(CL+'cliphist store',shell=True,input=b'newest text')
clips=lambda: sh(CL+'cliphist list').splitlines()
f=bus(f"exec python3 {T}/fake.py {T}/fake.log '{T}/cover%20art.jpg'");time.sleep(.8)
disp('hl.dsp.focus({ monitor = "T1" })');vp('m',300,300);time.sleep(.3)
opn=lambda w: (sh(S+f' call dot.open --what {w}'),wait(fan),time.sleep(.65))
# calendar
opn('calendar');shot('n1');key('Right');time.sleep(.5);shot('n2');key('Left','Up','Up');time.sleep(.5);shot('n3');key('Return');time.sleep(.4);sh(S+' call dot.open --what calendar');ok('the same call closes it',wait(lambda:not fan()))
# media
opn('media');time.sleep(.4);shot('n4')
pl=lambda:{p['player']:p for p in json.loads(sh(S+' call media.list'))}
ok('players are listed',set(pl())=={'fake','other'} and pl()['fake']['length']==247 and pl()['fake']['art'].endswith('cover art.jpg'),pl())
key('Right');ok('Right jumps 5 seconds',wait(lambda:'seek' in L()));a=int(re.findall(r'seek (\d+)',L())[-1]);key('Left');wait(lambda:L().count('seek')==2);b=int(re.findall(r'seek (\d+)',L())[-1]);ok('Left goes back',0<=b-(a-5)<=2,(a,b))
key('space');ok('Space pauses',wait(lambda:'playpause Fake' in L()));time.sleep(.6);shot('n5');key('Return');ok('Enter plays again',wait(lambda:L().count('playpause Fake')==2))
subprocess.run(['wtype','-M','shift','-k','Right','-m','shift']);ok('Shift and Right skip',wait(lambda:'next Fake' in L()));key('Down');time.sleep(.5);shot('n6');key('space');ok('Down changes to the other player',wait(lambda:'playpause Other' in L()),L());time.sleep(.3);key('Up');time.sleep(.3)
# the dial: 40 degrees each way at radius 130 round the dot
def dial(k): a=math.radians(-135+(-40+80*k));return D[0]+math.cos(a)*130,D[1]+math.sin(a)*130
n=L().count('seek');vp('m',*dial(.3),'d','w',60,'m',*dial(.5),'w',60,'m',*dial(.8),'w',120);ok('dragging the knob does not jump yet',L().count('seek')==n,L()[-80:]);shot('n7');vp('m',*dial(.8),'u');ok('letting go does',wait(lambda:L().count('seek')==n+1) and abs(int(re.findall(r'seek (\d+)',L())[-1])-.8*247)<4,L()[-60:])
vp('m',300,300);closed()
# clipboard
opn('clipboard');time.sleep(.5);shot('n8');key('Down');time.sleep(.5);shot('n9');key('Down');time.sleep(.2);key('Return');ok('Enter copies the chosen one',wait(lambda:'println' in sh('wl-paste')) and wait(lambda:not fan()),sh('wl-paste'));shot('o1')
opn('clipboard');typ('exam');time.sleep(.5);shot('o2');key('Return');ok('typing searches',wait(lambda:'example.org' in sh('wl-paste')),sh('wl-paste'));wait(lambda:not fan())
n=len(clips());opn('clipboard');key('Down','Down');time.sleep(.2);key('Delete');ok('Delete forgets the chosen one',wait(lambda:len(clips())==n-1) and not any('println' in c for c in clips()),clips());time.sleep(.4);key('Up');time.sleep(.2);key('Return');ok('a picture comes back as a picture',wait(lambda:'image/png' in sh('wl-paste -l')),sh('wl-paste -l'));wait(lambda:not fan())
ok('an entry that is gone does not empty the clipboard','gone' in sh(S+' call clipboard.copy --id 9999 2>&1') and 'image/png' in sh('wl-paste -l'))
# everything by keyboard
hov=lambda: None
sh(S+' call dot.toggle');wait(fan);time.sleep(.6);shot('o3');key('Left');time.sleep(.3);shot('o4');key('Left');time.sleep(.3);shot('o5');key('Up');time.sleep(.3);shot('o6');key('Up','Up');time.sleep(.3);shot('o7')
key('Tab');time.sleep(.2);closed()
def reach(k,steps):
    sh(S+' call dot.toggle');wait(fan);time.sleep(.5);key(*steps);time.sleep(.15);key(k);time.sleep(.5)
reach('Return',['Tab']);shot('o8');key('BackSpace');time.sleep(.5);shot('o9');ok('Backspace goes back, and stays open',fan());closed()
act=lambda:[m['active'] for m in get('desktop.monitors') if m['focused']][0]
sh(S+' call workspace.go --number 1');time.sleep(1.4);w=act();reach('Return',['ISO_Left_Tab']*4+['ISO_Left_Tab']*3);time.sleep(.3);w2=act();ok('a workspace by keyboard',w==1 and w2==8,(w,w2));closed();sh(S+' call workspace.go --number 1');disp('hl.dsp.focus({ monitor = "T1" })');time.sleep(1.4)
# right click by keyboard: Bluetooth is the third ring from the end
sh(S+' call dot.toggle');wait(fan);time.sleep(.5);key(*['ISO_Left_Tab']*3);time.sleep(.2);shot('p1');subprocess.run(['wtype','-M','shift','-k','Return','-m','shift']);ok('Shift and Enter do a right click',wait(lambda:get('bluetooth.on') is False or 'false' in sh(S+' get bluetooth.on')),get('bluetooth'));closed();sh(S+' call bluetooth.set_power --on true')
# the dot itself
at=lambda:layers()['T1']['sui-dot'][:2]
p0=at();sh(S+' call dot.toggle');wait(fan);time.sleep(.4);subprocess.run(['wtype','-M','ctrl','-k','Up','-m','ctrl']);time.sleep(.7);shot('p2');ok('Ctrl and arrows move the dot, fan open',at()[0]==p0[0] and at()[1]<p0[1]-300 and fan(),(p0,at()));subprocess.run(['wtype','-M','ctrl','-k','Left','-m','ctrl']);time.sleep(.7);shot('p3');typ('calc');time.sleep(.3);ok('and the keyboard still works there',fan());closed();time.sleep(.6);sh(S+' call dot.toggle');wait(fan);time.sleep(.4)
for k in('Down','Down','Right'): subprocess.run(['wtype','-M','ctrl','-k',k,'-m','ctrl']);time.sleep(.35)
closed();ok('and home again',at()==p0 and json.load(open(T+'/rst/sui/dot.json'))['T1']==[1.0,1.0],at())
f.terminate();ok('still one of each running',len(sh(f'pgrep -f "{T}/sui-t (daemon|ui)"').split())==2)
# The tray icon of the pretend program is a green square. It fills its own box only while it stands upright, whichever way its blade leans.
if f.poll() is not None: f=bus(f"exec python3 {T}/fake.py {T}/fake.log '{T}/cover%20art.jpg'")
wait(lambda:get('tray'),4)
def upright(n):
    vp('m',640,120);sh(S+' call dot.toggle');wait(fan);time.sleep(1.1);shot(n);closed();time.sleep(.6)
    v=subprocess.run(['magick',f'{T}/{n}.png','-alpha','off','-depth','8','rgb:-'],capture_output=True).stdout;W=1280
    g=[(i//3%W,i//3//W) for i in range(0,len(v),3) if abs(v[i]-64)<12 and abs(v[i+1]-192)<12 and abs(v[i+2]-96)<12]
    if len(g)<60: return 0
    x,y=zip(*g);return round(len(g)/((max(x)-min(x)+1)*(max(y)-min(y)+1)),2)
u={}
for n,x,y in(('u1',1244,764),('u2',36,764),('u3',1244,420),('u4',36,36)):
    a=dot()
    # A drag that goes nowhere would be a click.
    if (a[0]+30,a[1]+30)!=(x,y): vp('m',a[0]+30,a[1]+30,'w',40,'d','g',x,y,160,'u');time.sleep(1.4)
    u[n]=(dot(),upright(n))
ok('the tray icon stands upright from every corner',all(v[1]>.9 for v in u.values()) and len({v[0] for v in u.values()})==4,u)
f.terminate()
print(f'{sum(R)}/{len(R)}')
