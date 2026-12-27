# the battery: in the state, on the blade, and a warning when it runs low. Waits for the next full minute, so it takes up to 70 seconds.
from lib import *
P=T+'/power'
def bat(n,s,d='BAT0',**k):
    os.makedirs(f'{P}/{d}',exist_ok=True)
    for f,v in dict(type='Battery',capacity=n,status=s,**k).items(): open(f'{P}/{d}/{f}','w').write(f'{v}\n')
def tell(): open(P+'/power_supply','w').close()   # what the kernel does when a charger comes or goes
gone=lambda d:subprocess.run(['rm','-r',f'{P}/{d}'])
b=lambda:get('system.battery')
def eye(dx=-8,dy=-8):
    sh(f'grim -o T1 {T}/px.png');x,y=D[0]+dx+8,D[1]+dy+8;q=sh(f'magick {T}/px.png -format "'+'\\n'.join('%[fx:int(255*p{'+f'{round(x-8)},{round(y-8)}'+'}.'+c+')]' for c in 'rgb')+'" info:').split();return tuple(map(int,q))
coral=lambda c:c[0]>240 and 125<c[1]<160 and 95<c[2]<130
edge=lambda k=1:eye(13*k,21*k);row=lambda d:eye(82*math.cos(math.radians(d-135)),82*math.sin(math.radians(d-135)))   # places on the row with Wi-Fi, which goes from -56 to 56
bar=edge;green=lambda c:c[1]>c[0]+40 and c[1]>c[2]+40
amber=lambda c:c[0]>230 and 175<c[1]<215 and c[2]<100
open(T+'/rcfg/sui/config.json','w').write('{"sleep_after": 300}');disp('hl.dsp.focus({ monitor = "T1" })');vp('m',300,150);time.sleep(.6)
bat(82,'Discharging');tell();time.sleep(.5);ok('it is in the state',b()=={'level':82,'charging':False,'plugged':False,'low':False},b())
ok('unplugged, the dot has a green edge',wait(lambda:green(bar())),bar());ok('only on its lower side',max(bar(-1))<70,bar(-1));shot('b0');ok('the eyes are still there',amber(eye()),eye())
bat(5,'Discharging','mouse',scope='Device');ok('the battery of a mouse does not count',b()['level']==82,b())
bat(60,'Not charging','BAT1');ok('two batteries give the average',b()['level']==71,b());gone('BAT1')
sh(S+' call dot.toggle');wait(fan);time.sleep(.9);shot('b1');a,z=row(27),row(50);ok('the row with Wi-Fi is filled to 82%',green(a) and not green(z) and max(z)<70,(a,z));bat(40,'Discharging');tell();ok('and follows the battery while it is open',wait(lambda:not green(row(27)) and max(row(27))<70),row(27));bat(82,'Discharging');tell();closed()
bat(83,'Charging');tell();ok('charging is known',b()['charging'] is True and b()['plugged'] is True,b());ok('plugged in, it goes at once',wait(lambda:max(bar())<40),bar());sh(S+' call dot.toggle');wait(fan);time.sleep(.9);shot('b2');closed()
gone('BAT0');ok('a computer without one has none',b() is None or b() is True,b());sh(S+' call dot.toggle');wait(fan);time.sleep(.9);shot('b3');ok('and its row is plain',max(row(27))<70,row(27));closed();time.sleep(.5)
bat(50,'Discharging');tell();ok('unplugged, it comes back at once',wait(lambda:green(bar())),bar());bat(50,'Full');tell();wait(lambda:max(bar())<40)
bat(15,'Charging');ok('nearly empty but charging is not low',b()['low'] is False,b());time.sleep(1);ok('the eyes are amber',amber(eye()),eye())
bat(15,'Discharging');ok('15% is low',b()['low'] is True,b());ok('the eyes turn red within a minute',wait(lambda:coral(eye()),64),eye());ok('and so does the bar',coral(bar()),bar());shot('b4');time.sleep(8);ok('they stay red',coral(eye()),eye());shot('b5')
bat(16,'Charging');ok('plugging in turns them back at once',wait(lambda:amber(eye()),5),eye())
print(f'{sum(R)}/{len(R)}')
