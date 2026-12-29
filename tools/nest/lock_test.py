# the lock screen: the windows slide away, only the password opens it, and nothing private shows
from lib import *
L=T+'/lock.log';asked=lambda:len(open(L).read().split()) if os.path.exists(L) else 0
def st(): v=get('lock');return v if isinstance(v,dict) else {}
locked=lambda:st().get('phase')=='on'
def ws(): return {m['name']:m['activeWorkspace']['id'] for m in json.loads(hc('monitors -j'))}
def px(n,x,y): return tuple(int(v) for v in re.findall(r'\d+',sh(f'magick {T}/{n}.png -depth 8 -format "%[fx:int(255*p{{{x},{y}}}.r)],%[fx:int(255*p{{{x},{y}}}.g)],%[fx:int(255*p{{{x},{y}}}.b)]" info:')))
def lock(*a): return subprocess.run(f'{S} call system.lock '+' '.join(a),shell=True,capture_output=True,text=True,timeout=12)
F=T+'/rcfg/sui/config.json';json.dump({"face":"soft_cat","avatar_theme":True,"wall_clock":True,"sleep_after":300},open(F,'w'));time.sleep(.6)
# a window with a colour of its own on each monitor: if it shows while locked, something is wrong
w=[]
for m,c in (('T1','ff00ff'),('T2','00ff00')): disp('hl.dsp.focus({ monitor = "%s" })'%m);w.append(subprocess.Popen(['kitty','--config','NONE','--class','w'+m,'-o','background=#'+c,'-o','confirm_os_window_close=0','sleep','300'],stdout=-3,stderr=-3));wait(lambda:'class: w'+m in hc('clients'),6);time.sleep(.5)
disp('hl.dsp.focus({ monitor = "T1" })');vp('m',300,300);time.sleep(.4);b=ws();shot('a0')
wild=lambda n,W,H:[p for p in ((px(n,x,y)) for x in (60,W//3,W//2,W-200) for y in (60,H//3,H//2)) if p in ((255,0,255),(0,255,0))]
ok('both windows are there first',wild('a0',1280,800))
heir=lambda:'bool: true' in hc('getoption misc:allow_session_lock_restore');hc("eval 'hl.config({ misc = { allow_session_lock_restore = true } })'");ok('the setting for a second lock program is on',heir())
t=time.time();r=lock();dt=time.time()-t;ok('it locks, and says so once it is locked',locked() and r.returncode==0,(r,st()));ok('in about a second',dt<2.5,dt)
time.sleep(1.2);shot('a1');shot('a1b','T2');ok('and off while the lock is healthy, so hyprlock cannot push it aside',not heir());ok('no window shows on either monitor',not wild('a1',1280,800) and not wild('a1b',800,1280),(wild('a1',1280,800),wild('a1b',800,1280)))
ok('locking again changes nothing',lock().returncode==0 and locked());a=ws();ok('the windows are on another workspace',all(a[k]!=b[k] for k in b),(b,a))
# messages, agents and other programs
bus("notify-send -a Mail 'A secret title' 'and a secret text'").wait();time.sleep(.7);shot('a2');ok('a message does not open anything',not fan())
sh(S+' call dot.toggle');sh(S+' call dot.open --what clipboard');time.sleep(.4);ok('nobody opens the fan from outside',not fan() and not fan('T2'))
def raw(o):
    import socket
    s=socket.socket(socket.AF_UNIX);s.connect(T+'/r.sock');s.settimeout(3);s.sendall((json.dumps({**o,'id':1})+'\n').encode());return s.makefile().readline()
r=raw({'op':'call','action':'app.launch','args':{'id':'foot'},'from':'agent'});r2=raw({'op':'call','action':'window.close','args':{'address':'0x1'},'from':'agent'});ok('an agent that needs approval is refused at once','locked' in r2,r2)
r=raw({'op':'lock_over'});ok('nobody can say that the lock is over',locked() and 'password' in r,r)
# the password
typ('wrong');ok('typing opens the card',wait(fan));time.sleep(.4);shot('a3');n=asked();ok('nothing is checked before Enter',n==0);key('Return');ok('a wrong password keeps it locked',wait(lambda:'did not work' in st().get('note','')) and locked() and asked()==1,st());time.sleep(.1);shot('a4')
typ('blocked');key('Return');ok('a blocked account is said as it is',wait(lambda:'10 minutes' in st().get('note','')),st());time.sleep(.6);shot('a5')
key('Escape');ok('Escape folds the card, still locked',wait(lambda:not fan()) and locked());key('Super_L');ok('Super opens it',wait(fan));key('Super_L');ok('and folds it',wait(lambda:not fan()));time.sleep(1.2)
x,y=dot();vp('m',x+30,y+20,'l');ok('so does a click on the cat',wait(fan),(x,y));time.sleep(.4);vp('m',200,120,'l');time.sleep(.4);ok('a click elsewhere does not lose the card',fan())
typ('half');time.sleep(.2);t=time.time();ok('after ten seconds without anybody the card folds',wait(lambda:not fan(),13) and 8.5<time.time()-t<12.5,time.time()-t);time.sleep(3.4);shot('a6');shot('a6b','T2')
key('Return');wait(fan);time.sleep(.3);key('Return');time.sleep(.6);ok('and the half-typed password is gone',asked()==2,asked())
# a crash
u=sh(f'pgrep -f "{T}/sui-t ui"').split();subprocess.run(['kill','-9',*u]);time.sleep(.25);shot('b0');ok('a crash of the dot does not open it',locked() and not wild('b0',1280,800));ok('a new one takes the lock over',wait(lambda:sh(f'pgrep -f "{T}/sui-t ui"').split() not in ([],u),4));time.sleep(2);shot('b1');ok('with the clock back',not wild('b1',1280,800) and wait(lambda:'sui-dot' in layers().get('T1',{})))
d=open(T+'/rig.pid').read().strip();subprocess.run(['kill','-9',d]);ok('sui starts again after a crash of all of it',wait(lambda:locked(),6),st());open(T+'/rig.pid','w').write(sh(f'pgrep -f "{T}/sui-t daemon"').split()[0]) if locked() else 0;time.sleep(2);shot('b2');ok('still nothing to see',not wild('b2',1280,800))
# a new monitor while locked
hc('output create headless T3');time.sleep(1.8);ms=[m['name'] for m in json.loads(hc('monitors -j'))];k=[m for m in ms if m not in('T1','T2')][0];shot('b3',k);ok('a new monitor is locked too',px('b3',400,60)==px('b3',420,60) and 'sui-dot' in layers().get(k,{}),layers().get(k));hc('output remove '+k);time.sleep(.8);ok('and may leave again',locked())
typ('horse');time.sleep(.3);n=asked();key('Return');ok('the right password opens it',wait(lambda:get('lock') in (None,True,''),4),get('lock'));ok('every monitor goes back to its workspace',wait(lambda:ws()==b),(b,ws()));time.sleep(.9);shot('c1');shot('c1b','T2');ok('and that setting is as it was',heir());ok('the windows are back',wild('c1',1280,800) and wild('c1b',800,1280))
ok('the dot works as before',(sh(S+' call dot.toggle'),wait(fan))[1]);time.sleep(.5);shot('c2');closed()
ok('no rule is left that shows the dot above another lock','sui-lock' not in os.listdir(T) and not os.path.exists(T+'/r.lock'))
r=lock('--now true');ok('without the slide the workspace stays',locked() and ws()==b,(r,ws()));time.sleep(.6);shot('c3');ok('and it is solid',not wild('c3',1280,800));typ('horse');key('Return');ok('open again',wait(lambda:not locked() and get('lock') in(None,True,''),4))
g=open(T+'/rst/sui/actions.log').read() if os.path.exists(T+'/rst/sui/actions.log') else sh(f'cat {T}/rst/*/actions.log {T}/rst/actions.log');ok('no password is written down',not any(p in g+open(T+'/rig.log').read() for p in('horse','wrong','blocked')),'')
# another program holds the lock
ok('the other lock program was never needed',not os.path.exists(T+'/other.log'))
time.sleep(1.2);ok('one of each running, no guard left',wait(lambda:len(sh(f'pgrep -f "{T}/sui-t (daemon|ui)"').split())==2,2),sh(f'pgrep -af "{T}/sui-t"'))
[p.terminate() for p in w];print(f'{sum(R)}/{len(R)}')
