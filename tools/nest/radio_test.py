from lib import *
import math
L=lambda f='sys.log': open(T+'/'+f).read()
nets=lambda:{n['name']:n for n in json.loads(sh(S+' call network.list'))}
disp('hl.dsp.focus({ monitor = "T1" })');vp('m',300,300)
n=nets();ok('networks merge by name, connected first',list(n)[:2]==['Home','Office'] and n['Home']['connected'] and n['Home']['strength']==82 and len(n)==9,list(n))
ok('what each needs',[n[k]['needs'] for k in('Home','Neighbour 5G','Cafe Garden','Phone of Mei','Campus')]==['','password','','password','setup'],n)
def ring(i,r=82):
    a=math.radians(-135+(-40.5+27*i));return D[0]+math.cos(a)*r,D[1]+math.sin(a)*r
# blades of a corner fan with six slots: slot k from the left end to the top
def slot(k,n=6,step=18.5,r=170):
    a=math.radians(-135+(k-(n-1)/2)*step);return D[0]+math.cos(a)*r,D[1]+math.sin(a)*r
sh(S+' call dot.toggle');wait(fan);time.sleep(.5);shot('f0');vp('m',*ring(0),'w',60,'l','w',600);shot('f1');ok('opening it scans',wait(lambda:'scan' in L()),L())
vp('m',*slot(1),'w',250);shot('f2');vp('m',300,300,'m',*slot(2),'s',2,'w',500);shot('f3')
vp('m',300,300);key('Down','Down');time.sleep(.5);shot('f4');key('Up','Up','Up','Up','Up','Up');time.sleep(.5);shot('f9');key('Escape');closed();ok('Escape closes',not fan())
# password: wrong, then right. Neighbour is the first unsaved one.
def openw(i): sh(S+' call dot.toggle');wait(fan);time.sleep(.3);vp('m',*ring(i),'w',40,'l','w',500,'m',300,300);time.sleep(.1)
openw(0);key('Down','Down','Down');time.sleep(.2);key('Return');time.sleep(.5);typ('wrong horse');time.sleep(.3);shot('f5');key('Return');time.sleep(.5);shot('f6');ok('a wrong password is noticed and asked again',wait(lambda:'delete N4' in L(),4),L());time.sleep(.5);shot('f7')
typ('correct horse');key('Return');ok('the right one connects',wait(lambda:nets()['Neighbour 5G']['connected'],4));time.sleep(.6);shot('f8');closed()
ok('no password in the log',all('horse' not in l and '(hidden)' in l for l in open(T+'/rst/sui/actions.log') if 'password' in l) and '(hidden)' in open(T+'/rst/sui/actions.log').read());ok('saved but refused asks for a new one','wrong password' in sh(S+' call network.connect --name Office 2>&1'))
sh(S+" call network.connect --name Office --password 'correct horse'");ok('a saved network gets the new password and keeps the rest',"update S2 keeps ['802-11-wireless', '802-11-wireless-security', 'connection', 'ipv4'] key-mgmt wpa-psk" in L() and nets()['Office']['connected'],L())
sh(S+" call network.connect --name 'Cafe Garden'");ok('an open network needs nothing',nets()['Cafe Garden']['connected'] and 'add Cafe Garden open' in L())
ok('short password refused at once','at least 8' in sh(S+" call network.connect --name Library --password abc 2>&1"));ok('company login refused','login name' in sh(S+" call network.connect --name Campus 2>&1"));ok('unknown name refused','out of range' in sh(S+" call network.connect --name Nope 2>&1"))
sh(S+' call network.disconnect');ok('leaving works',wait(lambda:not any(x['connected'] for x in nets().values())))
# bluetooth
openw(1);time.sleep(.5);shot('g1');ok('search runs while open','find on' in L());b={x['name']:x for x in json.loads(sh(S+' call bluetooth.list'))};ok('devices found, nameless ones left out',list(b)==['WH-1000XM5','MX Master 3S','Keychron K3','Galaxy S24'] and b['WH-1000XM5']['battery']==80,list(b))
key('Down','Down','Down');time.sleep(.2);key('Return');time.sleep(.4);shot('g2');ok('a new device pairs and connects',wait(lambda:'connect AA_03' in L() and 'agent answered' in L(),4),L());time.sleep(.9);shot('g3')
key('Down');time.sleep(.2);key('Return');time.sleep(1.4);shot('g4');vp('m',*ring(1),'w',50,'r','w',300);ok('right click switches it off',wait(lambda:'bt False' in L()));time.sleep(.4);shot('g5');closed();sh(S+' call bluetooth.set_power --on true')
ok('search ends by itself',wait(lambda:L().rstrip().split('find on')[-1].count('find off')>=1,11),L()[-300:])
ok('still one of each running',len(sh('pgrep -f "nest/sui-t (daemon|ui)"').split())==2)
print(f'{sum(R)}/{len(R)}')
