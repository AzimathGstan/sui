from lib import *
import datetime as dt
disp('hl.dsp.focus({ monitor = "T1" })');vp('m',300,300);time.sleep(.3)
O=lambda:(sh(S+' call dot.open --what calendar'),wait(fan),time.sleep(.6))
sh(S+' call dot.open --what calendar');wait(fan);time.sleep(.09);shot('c0');time.sleep(.5);shot('c1')
key('Down','Down','Right');time.sleep(.3);shot('c2');key('Page_Down','Page_Down');time.sleep(.3);shot('c3');key('Home');time.sleep(.3);shot('c4')
# left-most tile and the arrows of the month, with the mouse; grid is 290 wide and ends 36 px left of the dot
L_=D[0]-36-290;Tp=D[1]+22-(58+6*38)
vp('m',L_+20,Tp+19,'w',80);shot('c5');vp('m',L_+20,Tp+19,'l');time.sleep(.3);shot('c6');vp('m',L_+42*3+19,Tp+62+38*2+17,'l');time.sleep(.3);shot('c7');vp('s',2);time.sleep(.3);shot('c8')
ok('clicks inside keep it open',fan());vp('m',300,300,'l');ok('a click elsewhere closes it',wait(lambda:not fan()))
O();typ('calc');time.sleep(.4);shot('c9');ok('typing still starts the chat',fan());closed()
sh(S+' call dot.toggle');wait(fan);time.sleep(.3)
for i in range(9):
    for k in (['Up','Up','Left','Left'] if i==0 else ['Right'] if i%3 else ['Down','Left','Left']): subprocess.run(['wtype','-M','ctrl','-k',k,'-m','ctrl']);time.sleep(.08)
    time.sleep(.35)
    if i==0: O()
    time.sleep(.3);shot(f'q{i}b')
ok('it moves with the dot',fan());closed();print(f'{sum(R)}/{len(R)}')
