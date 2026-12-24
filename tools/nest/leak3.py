from cost import *
CL='XDG_CACHE_HOME=%s/rcache CLIPHIST_DB_PATH=%s/rcache/clip.db '%(T,T)
for i in range(30): subprocess.run(CL+'cliphist store',shell=True,input=f'copied thing number {i}'.encode())
for c in ('red','green','blue','gold','teal','plum'): sh(f'magick -size 900x600 gradient:{c}-black png:- | '+CL+'cliphist store')
f=bus(f"exec python3 {T}/fake.py {T}/fake.log '{T}/cover%20art.jpg'");time.sleep(.6)
vp('m',300,300);show('start')
def o(w,*k):
    sh(S+f' call dot.open --what {w}');wait(fan);time.sleep(.35)
    for x in k: key(x);time.sleep(.05)
    time.sleep(.1);closed()
for r in range(4):
    for i in range(3): o('calendar','Page_Down','Down','Page_Down');o('media','Down','space');o('clipboard','Down','Down','Down','Down')
    o('wifi','Down');o('bluetooth','Down');show('11 fans, new ones too')
for w in ('calendar','media','clipboard'): sh(S+f' call dot.open --what {w}');wait(fan);time.sleep(1);sample(w+' left open',5);closed();time.sleep(.3)
f.terminate();time.sleep(3)
open(T+'/rcfg/sui/config.json','w').write('{"sleep_after":86400}');time.sleep(2);sample('awake, idle, two monitors',12);show('end')
