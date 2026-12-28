# the history of what was copied, as a list to read and search, and lists that keep their direction
from lib import *
CL='XDG_CACHE_HOME=%s/rcache CLIPHIST_DB_PATH=%s/rcache/clip.db '%(T,T)
def put(s): subprocess.run(CL+'cliphist store',shell=True,input=s.encode())
for s in ['the oldest of them','https://example.org/a/very/long/address/that/goes/on?with=many&things=in&it=and&more=of&them=still','short','    fn main() {\n        println!("several lines");\n    }','中文剪貼簿內容','A long note. '+'It has many words so that it needs more than one line to be read. '*3,'seven','eight']: put(s)
sh(CL+f'cliphist store < "{T}/g1.png"');put('newest text')
clips=lambda:sh(CL+'cliphist list').splitlines();got=lambda:sh('wl-paste -n')
def opn(): sh(S+' call dot.open --what clipboard');r=wait(fan);time.sleep(.75);return r
def picked(*k):
    subprocess.run(['wl-copy','nothing']);opn();key(*k) if k else None;time.sleep(.25);key('Return');wait(lambda:not fan());wait(lambda:got()!='nothing');time.sleep(.2);return got()
disp('hl.dsp.focus({ monitor = "T1" })');vp('m',300,300);time.sleep(.3);n=len(clips())
opn();shot('c1');at=dot();boxes=[]
for k in range(6): key('Down');time.sleep(.3);shot(f'd{k}');boxes.append(dot())
ok('the dot stays where it is while the list moves',all(b==at for b in boxes),boxes);closed();time.sleep(.3)
r=picked('Down','Down','Down');ok('Down chooses one after another',r=='seven',r)
r=picked('Up');ok('Up from the first goes to the last',r=='the oldest of them',r)
opn();typ('several');time.sleep(.4);shot('e1');key('Return');ok('typing searches, and copies it as it was',wait(lambda:'    println!' in got() and '\n' in got()),got())
opn();typ('zzzz');time.sleep(.3);shot('e2');key('Escape');time.sleep(.3);ok('Escape first clears the search',fan());key('Escape');ok('then closes',wait(lambda:not fan()))
opn();subprocess.run(['wtype','-M','alt','-k','3','-m','alt']);ok('Alt and 3 take the third',wait(lambda:not fan()) and wait(lambda:got()=='eight'),got())
n=len(clips());opn();typ('short');time.sleep(.3);key('Delete');ok('Delete forgets the chosen one',wait(lambda:len(clips())==n-1) and not any('short' in c for c in clips()));ok('and the list stays open, still searching',fan());time.sleep(.3);shot('e3');closed();time.sleep(.3)
opn();key('BackSpace');time.sleep(.6);shot('e4');ok('Backspace goes back to the fan',fan());closed();time.sleep(.3)
sh(S+' call dot.open --what clipboard');typ('address');time.sleep(1);key('Return');ok('typing before the list is there works too',wait(lambda:'example.org' in got()),got())
# a held key: the Wi-Fi list turns without changing its direction
sh(S+' call dot.open --what wifi');time.sleep(1);p=subprocess.Popen(['wtype','-P','Down','-s','1500','-p','Down'])
for k in range(5): time.sleep(.22);shot(f'w{k}')
p.wait();time.sleep(.5);shot('w5');ok('the list is still open after a held key',fan());closed()
ok('still one of each running',len(sh(f'pgrep -f "{T}/sui-t (daemon|ui)"').split())==2)
print(f'{sum(R)}/{len(R)}')
