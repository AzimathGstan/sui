from lib import *
from cost import show
import random
random.seed(4);disp('hl.dsp.focus({ monitor = "T1" })');vp('m',300,300);n=0
for i in range(16):
    x,y=dot();px,py=random.choice([(36,36),(1244,36),(36,764),(1244,764),(640,400)]);t=[250,160,120,90][i%4]
    if abs(px-x-30)+abs(py-y-30)<60: px,py=(640,400) if (px,py)!=(640,400) else (36,36)
    vp('m',x+30,y+30,'w',40,'d','g',px,py,t,'u');time.sleep(.25);a=dot();good=abs(a[0]+30-px)<10 and abs(a[1]+30-py)<10;n+=good
    if not good: print('     lost at',t,'ms',(x,y),'->',(px,py),'stopped',a)
    if fan(): closed()
ok('16 fast drags',n==16,n);show('memory')
