from lib import *
CL='XDG_CACHE_HOME=%s/rcache CLIPHIST_DB_PATH=%s/rcache/clip.db '%(T,T)
for s in ['oldest thing copied','a link: https://example.org/some/long/path?with=things&more=of-them','中文剪貼簿內容','fn main() { println!("hello"); }','newest text']: subprocess.run(CL+'cliphist store',shell=True,input=s.encode())
sh(CL+f'cliphist store < "{T}/cover art.jpg"')
f=bus(f"exec python3 {T}/fake.py {T}/fake.log '{T}/cover%20art.jpg'");time.sleep(.6)
disp('hl.dsp.focus({ monitor = "T1" })');vp('m',300,300);time.sleep(.3)
sh(S+' call dot.toggle');wait(fan);time.sleep(.4)
c=lambda *k:[(subprocess.run(['wtype','-M','ctrl','-k',x,'-m','ctrl']),time.sleep(.1)) for x in k]
c('Up','Up','Left','Left')
for i in range(9):
    if i: c(*(['Right'] if i%3 else ['Down','Left','Left']))
    time.sleep(.45)
    if not fan(): sh(S+' call dot.toggle');wait(fan);time.sleep(.4)
    key('Tab','Tab');time.sleep(.15);shot(f'q{i}a')
    for n,w in (('b','calendar'),('c','media'),('d','clipboard')): sh(S+f' call dot.open --what {w}');time.sleep(.65);shot(f'q{i}{n}')
    key('BackSpace');time.sleep(.3)
ok('it stayed open all the way',fan());closed();f.terminate()
