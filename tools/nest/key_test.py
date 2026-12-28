# the questions of the keyring: a real gnome-keyring with a folder and a bus of its own, and GNOME's own library as a second program that asks
from lib import *
H=T+'/kr';subprocess.run(['rm','-rf',H]);os.makedirs(H+'/run',mode=0o700);os.chmod(H+'/run',0o700)
E=dict(os.environ,DBUS_SESSION_BUS_ADDRESS=open(T+'/bus.txt').read().strip(),HOME=H,XDG_DATA_HOME=H+'/data',XDG_RUNTIME_DIR=H+'/run')
run=lambda *a,i=None:subprocess.Popen(a,env=E,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
def end(p,t=6):
    try: o=p.communicate(timeout=t);return p.returncode,o[0].strip()
    except subprocess.TimeoutExpired: p.kill();return 'still waiting',''
def store(w): p=run('secret-tool','store','--label=Demo','what',w);p.stdin.write('the secret');p.stdin.close();p.stdin=None;return p
look=lambda w:run('secret-tool','lookup','what',w)
U=lambda:get('unlock') if isinstance(get('unlock'),dict) else {}
card=lambda k='':wait(lambda:fan() and U() and not U()['busy'] and k in json.dumps(U()),6)
def word(s): typ(s);key('Return');time.sleep(.5)
log=lambda:open(T+'/rst/sui/actions.log').read()
disp('hl.dsp.focus({ monitor = "T1" })');vp('m',300,300);time.sleep(.3)
ok('sui answers for the keyring',wait(lambda:'sui' in subprocess.run(['busctl','--address='+E['DBUS_SESSION_BUS_ADDRESS'],'status','org.gnome.keyring.SystemPrompter'],capture_output=True,text=True).stdout,4))
d=run('gnome-keyring-daemon','--foreground','--components=secrets','--control-directory='+H+'/run/keyring');time.sleep(1)
a=store('one');ok('a new keyring asks for a password at the dot',card('new keyring'),U());time.sleep(.5);shot('k1');word('first try');shot('k2');word('something else');shot('k3');ok('two different ones do not count',a.poll() is None and fan())
word('horse battery');word('horse battery');ok('the same one twice makes it',end(a)==(0,'') and wait(lambda:not fan()));ok('the keyring is there and encrypted',any('the secret' not in open(f'{H}/data/keyrings/{f}','rb').read().decode('latin1') for f in os.listdir(H+'/data/keyrings') if f.endswith('.keyring')),os.listdir(H+'/data/keyrings'))
ok('and gives the secret back',end(look('one'))==(0,'the secret'))
def lock(): subprocess.run(['busctl','--address='+E['DBUS_SESSION_BUS_ADDRESS'],'call','org.freedesktop.secrets','/org/freedesktop/secrets','org.freedesktop.Secret.Service','Lock','ao','1','/org/freedesktop/secrets/aliases/default'],capture_output=True);time.sleep(.3)
lock();a=look('one');ok('a locked one asks again',card());time.sleep(.5);shot('k4');word('wrong horse');ok('a wrong password is asked again',card('ncorrect') and a.poll() is None,U());time.sleep(.3);shot('k5')
word('horse battery');ok('the right one opens it',end(a)==(0,'the secret') and wait(lambda:not fan()))
lock();a=look('one');card();time.sleep(.3);typ('half');key('Escape');r=end(a);ok('Escape refuses',r[0]!=0 and r[0]!='still waiting' and wait(lambda:not fan()),r)
a=look('one');card();time.sleep(.3);vp('m',300,300,'l');time.sleep(.6);x,y=dot();vp('m',x-300,y-250,'l');time.sleep(.5);ok('a click elsewhere does not lose the card',a.poll() is None and fan() and isinstance(get('unlock'),dict));word('horse battery');r=end(a);ok('and it still works after that',r==(0,'the secret'),r)
# GNOME's library as the program that asks
ASK="""import gi,sys
gi.require_version('Gcr','3')
from gi.repository import Gcr
p=Gcr.SystemPrompt.open(5,None);p.set_message('Unlock Login Keyring');p.set_description('The login keyring did not get unlocked when you logged into your computer.')
if sys.argv[1]=='tick': p.set_choice_label('Automatically unlock this keyring whenever I am logged in');p.set_choice_chosen(False);print(p.password(None),p.get_choice_chosen())
else: p.set_message('Store passwords unencrypted?');p.set_description('');p.set_continue_label('_Continue');print(int(p.confirm(None)))
"""
def ask(k): return run('python3','-c',ASK,k)
a=ask('tick');ok('a question with a box to tick',card('whenever'),U());time.sleep(.5);shot('k6');key('Tab');time.sleep(.2);shot('k7');mod=subprocess.run(['wtype','-M','alt','-k','space','-m','alt']);time.sleep(.4);shot('k8');word('pässwört');r=end(a);ok('Tab and Alt with Space tick it, and foreign letters arrive',r==(0,'pässwört True'),r)
a=ask('tick');card('whenever');time.sleep(.4);word('plain');r=end(a);ok('without a tick it stays off',r==(0,'plain False'),r)
a=ask('sure');ok('a question with only yes and no',card('unencrypted'),U());time.sleep(.5);shot('k9');key('Return');typ('x');time.sleep(.5);ok('Enter alone does not say yes',a.poll() is None and fan());key('Tab','Tab');time.sleep(.2);key('Return');r=end(a);ok('the second button does',r==(0,'1'),r)
a=ask('sure');card('unencrypted');time.sleep(.4);key('Tab');key('Return');r=end(a);ok('the first one says no',r==(0,'0'),r)
a=ask('tick');card('whenever');a.kill();ok('a program that dies takes its question along',wait(lambda:not fan(),4))
a=ask('tick');card('whenever');b=ask('sure');time.sleep(.8);word('one');r=end(a);ok('two at once wait in line',r[1]=='one False' and card('unencrypted'),(r,U()));key('Escape');ok('and the second is answered too',end(b)==(0,'0'))
g=log();ok('no password in the log',not any(w in g for w in('horse','pässwört','plain','half')) and 'password' in g,g)
ok('the grey window never came',not sh(f'pgrep -f "gcr-prompter" | xargs -rI@ sh -c "tr \'\\0\' \'\\n\' < /proc/@/environ | grep -x HOME={H}"'))
ok('still one of each running',len(sh(f'pgrep -f "{T}/sui-t (daemon|ui)"').split())==2)
d.terminate();print(f'{sum(R)}/{len(R)}')
