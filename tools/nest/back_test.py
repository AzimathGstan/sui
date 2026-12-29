# from an empty workspace back to a window: the avatar shrinks and goes to its edge, and can be seen all the way
from lib import *
import numpy as np
F=T+'/rcfg/sui/config.json';open(F,'w').write(json.dumps({"face":"soft_cat","avatar_theme":True,"wall_clock":True,"dodge":False,"sleep_after":300}))
# as wide as a real monitor, because the way has to be long
W,H=1920,1080;MON=lambda w,h:hc(f"""eval 'hl.monitor({{ output = "T1", mode = "{w}x{h}@60", position = "0x0", scale = 1 }}); hl.monitor({{ output = "T2", mode = "800x1280@60", position = "{w}x0", scale = 1 }})'""")
MON(W,H);time.sleep(1.5);disp('hl.dsp.focus({ monitor = "T1" })')
w=subprocess.Popen(['kitty','--config','NONE','-o','confirm_os_window_close=0','sleep','90'],stdout=-3,stderr=-3);wait(lambda:'class: kitty' in hc('clients'),6);time.sleep(2)
ws=json.loads(hc('activeworkspace -j'))['id'];go=lambda n:disp(f'hl.dsp.focus({{ workspace = {n} }})')
def film(f,s):
    # where the yellow eyes are, in every picture of a film
    p=subprocess.Popen(f"exec wf-recorder -y -o T1 -r 30 -c libx264 -f {T}/bk.mp4",shell=True,stdout=-3,stderr=-3);time.sleep(.8);f();time.sleep(s);p.send_signal(2);p.wait(8)
    a=np.frombuffer(subprocess.run(['ffmpeg','-loglevel','error','-i',T+'/bk.mp4','-f','rawvideo','-pix_fmt','rgb24','-'],capture_output=True).stdout,np.uint8).reshape(-1,H,W,3);l=[]
    for x in a: r,g,b=(x[...,i].astype(int) for i in range(3));y=np.nonzero((r>185)&(g>185)&(b<150)&(r-b>70));l.append((int(y[1].mean()),int(y[0].mean())) if len(y[0])>3 else None)
    return l
def gone(l):
    n=m=0
    for x in l: n=0 if x else n+1;m=max(m,n)
    return m
for name,px,py in (('the right',W-36,H-60),('the far left',36,300)):
    x,y=dot();vp('m',x+30,y+30,'w',40,'d','g',px,py,200,'u','m',700,500);time.sleep(.8)
    go(ws+4);time.sleep(3.2);l=film(lambda:go(ws),3.2);n=gone(l)
    # a fast step or a blink may hide the eyes for a picture or two
    ok(f'to {name}: never gone',len(l)>60 and n<=3,(n,l));x,y=dot();ok(f'to {name}: it arrives',abs(x+30-px)<12 and abs(y+30-py)<12,(x,y))
w.terminate();MON(1280,800);time.sleep(1);print(f'{sum(R)}/{len(R)}')
