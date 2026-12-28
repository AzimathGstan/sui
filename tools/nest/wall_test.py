# the wallpaper: it is shown, also from a folder whose name ends in "d", and changes with the settings
from lib import *
from cost import *
import glob
F=T+'/rcfg/sui/config.json';C=T+'/rcache/sui/wall-*'
def px(m): sh(f'grim -o {m} {T}/px.png');return tuple(map(int,sh(f'magick {T}/px.png -format "%[fx:int(255*p{{400,400}}.r)] %[fx:int(255*p{{400,400}}.g)] %[fx:int(255*p{{400,400}}.b)]" info:').split()))
near=lambda a,b:all(abs(x-y)<4 for x,y in zip(a,b))
def use(p,c,what): open(F,'w').write(json.dumps({'wallpaper':p}));ok(what,wait(lambda:near(px('T1'),c) and near(px('T2'),c),5),(px('T1'),px('T2')))
for d,n,c in (('wall','a.png','#204060'),('hd','夜 b.png','#604020')): os.makedirs(f'{T}/{d}',exist_ok=True);subprocess.run(['magick','-size','300x200','xc:'+c,'png:-'],stdout=open(f'{T}/{d}/{n}','wb'))
use(T+'/wall/a.png',(32,64,96),'a picture is shown on both monitors');use(T+'/hd/夜 b.png',(96,64,32),'also from a folder that ends in "d", with other letters in the name')
n=len(glob.glob(C));ok('one cut copy for each monitor and picture',n==4,glob.glob(C))
time.sleep(1);p=[x for x in pids() if ' ui' in open(f'/proc/{x}/cmdline').read().replace('\0',' ')][0];kb=int([l for l in open(f'/proc/{p}/status') if l.startswith('RssShmem')][0].split()[1]);ok('its memory is given back once it is on the screen',kb<2500,f'{kb} kB')
use('',(17,17,17),'without the setting it goes away')
print(f'{sum(R)}/{len(R)}')
