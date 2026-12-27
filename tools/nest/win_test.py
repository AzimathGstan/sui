from lib import *
import math
disp('hl.dsp.focus({ monitor = "T1" })');sh(S+' call workspace.go --number 9');disp('hl.dsp.focus({ monitor = "T1" })');vp('m',300,200)
f=T+'/typed.txt';sh('rm -f '+f)
def kitty(cmd): subprocess.Popen(['kitty','--config','NONE','-o','remember_window_size=no','-o','confirm_os_window_close=0','sh','-c',cmd],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
def wins(): return json.loads(hc('clients -j'))
def killw():
    for w in wins(): disp('hl.dsp.window.close({ window = "address:'+w['address']+'" })')
    return wait(lambda:not wins())
# drag, now quick ones, the first while the workspace wheel is showing
time.sleep(.3);vp('m',*D,'w',60,'d','g',200,150,250,'u');ok('a quick drag carries the dot along, and it settles at the edge',wait(lambda:abs(dot()[0]-170)<8 and dot()[1]==6),dot())
time.sleep(.3);x,y=dot();vp('m',x+30,y+30,'w',60,'d','g',640,400,200,'u');ok('in the middle it stays where it is dropped',wait(lambda:abs(dot()[0]-610)<8 and abs(dot()[1]-370)<8),dot())
ok('no leftover click layer',wait(lambda:'sui-catch' not in layers()['T1']))
# fan from nine places: everything must be on screen, checked by comparing the drawn edge
out=[]
for i,(px,py) in enumerate([(36,36),(640,36),(1244,36),(36,400),(640,400),(1244,400),(36,764),(640,764),(1244,764)]):
    x,y=dot();vp('m',x+30,y+30,'w',40,'d','g',px,py,160,'u','m',640,250 if py>300 else 600);time.sleep(.35)
    sh(S+' call dot.toggle');wait(fan);time.sleep(.45);shot(f'p{i}');typ('ter');time.sleep(.4);shot(f'q{i}');closed();time.sleep(.12)
ok('and home',wait(lambda:dot()==HOME),dot());vp('m',300,200)
# keyboard focus with a real window
kitty(f'cat > {f}');wait(wins);time.sleep(.8);n=bus("notify-send 'Hi' 'there'");wait(fan);time.sleep(.3);typ('abc');key('Return');time.sleep(.3);ok('a message does not take the keyboard',open(f).read()=='abc\n',open(f).read())
sh(S+' call notification.clear');wait(lambda:not fan());sh(S+' call dot.toggle');wait(fan);time.sleep(.3);typ('zzz');time.sleep(.2);closed();time.sleep(.1);typ('def');key('Return');time.sleep(.3);ok('typing goes to the dot, then back to the window',open(f).read()=='abc\ndef\n',open(f).read())
sh(S+' call dot.toggle');wait(fan);time.sleep(.6);shot('w0');closed()
# full screen
a=wins()[0]['address'];disp('hl.dsp.window.fullscreen({ window = "address:'+a+'" })');ok('full screen is noticed',wait(lambda:[m['full'] for m in get('desktop.monitors') if m['name']=='T1'][0]));time.sleep(.6);shot('w1');disp('hl.dsp.window.fullscreen({ window = "address:'+a+'" })');time.sleep(.3);killw()
# dodging real text
time.sleep(.5);open(T+'/fill.sh','w').write("printf '\\033[?25l'; c=$(tput cols); r=$(tput lines); python3 -c \"import sys;c,r=int(sys.argv[1]),int(sys.argv[2]);t='agent files.move holiday-01.jpg to Pictures, done, 9 files moved, nothing skipped, undo with files.undo ';print(chr(10)*(r-16)+(t*99)[:c*15],end='',flush=True)\" $c $r; sleep 100")
time.sleep(.1);kitty('sleep .3; sh '+T+'/fill.sh');wait(wins);t=time.time();ok('moves away from text',wait(lambda:dot()!=HOME,9),dot());print('     to',dot(),f'after {time.time()-t:.1f} s');time.sleep(1.5);ok('to a clear place on the right',dot()[0]==HOME[0],dot());shot('w2');killw();t=time.time();ok('goes home when it is free',wait(lambda:dot()==HOME,9),dot());print(f'     after {time.time()-t:.1f} s')
# the whole right side is taken: another edge
open(T+'/fill.sh','w').write("printf '\\033[?25l'; python3 -c \"import sys;c,r=int(sys.argv[1]),int(sys.argv[2]);t='agent files.move holiday-01.jpg to Pictures, done, 9 files moved ';print(chr(10).join(' '*(c-24)+(t*9)[i:i+23] for i in range(r-1)),end='',flush=True)\" $(tput cols) $(tput lines); sleep 100")
time.sleep(4);kitty('sleep .3; sh '+T+'/fill.sh');wait(wins);wait(lambda:dot()!=HOME,9);time.sleep(1.5);a=dot();ok('with the right side taken it goes to another edge',a[0]<1000 and (a[0]==6 or a[1] in (6,734)),a);shot('w3');killw();wait(lambda:dot()==HOME,9)
print(f'{sum(R)}/{len(R)}')
