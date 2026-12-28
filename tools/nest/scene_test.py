# the theme of an avatar: its wallpaper, sui's colours and the edges of the windows, all with one setting
from lib import *
from cost import *
F=T+'/rcfg/sui/config.json'
conf=lambda:json.load(open(F))
def px(m,x,y): sh(f'grim -o {m} {T}/px.png');return tuple(map(int,sh(f'magick {T}/px.png -format "%[fx:int(255*p{{{x},{y}}}.r)] %[fx:int(255*p{{{x},{y}}}.g)] %[fx:int(255*p{{{x},{y}}}.b)]" info:').split()))
near=lambda a,b,d=6:all(abs(x-y)<=d for x,y in zip(a,b))
edge=lambda k='active':json.loads(sh(f'hyprctl getoption general:col.{k}_border -j'))['gradient']
def mem():
    r=[]
    for p in pids():
        s=open(f'/proc/{p}/status').read();g=lambda k:next(int(l.split()[1]) for l in s.splitlines() if l.startswith(k))/1024
        r.append((g('VmRSS')+g('VmSwap'),g('VmHWM')))
    return round(sum(a for a,_ in r),1),round(sum(b for _,b in r),1)
# a reload forgets the monitors of this hidden desktop
MON="""hyprctl eval 'hl.monitor({ output = "T1", mode = "1280x800@60", position = "0x0", scale = 1 }); hl.monitor({ output = "T2", mode = "800x1280@60", position = "1280x0", scale = 1 }); hl.monitor({ output = "WAYLAND-1", disabled = true })'"""
SUN=(int(1280*.30),int(800*.56))
subprocess.run(['magick','-size','2560x1600','plasma:#204060-#604020',T+'/own.png'])
sh("hyprctl eval 'hl.config({ general = { col = { active_border = { colors = { \"rgba(112233ff)\", \"rgba(44556680)\" }, angle = 45 }, inactive_border = \"rgba(01020304)\" } } })'");own=(edge(),edge('inactive'))
open(F,'w').write(json.dumps({'face':'soft_cat','wallpaper':T+'/own.png','colors':{'ink':'#ffffff'}}));wait(lambda:sh(S+' get config.face').strip('"')=='soft_cat');time.sleep(2.5)
a=px('T1',*SUN);ok('first the own picture, and the own edges',not near(a,(255,227,194)) and edge()==own[0],(a,own))
sh(S+' call theme.set_avatar --on true');ok('the sun is up',wait(lambda:near(px('T1',*SUN),(255,227,194)),4),px('T1',*SUN));ok('on the upright monitor too',near(px('T2',int(800*.30),int(1280*.56)),(255,227,194)))
c=get('config.colors');ok('the colours come along, the own ones stay',c['accent']=='#f6b1c3' and c['ink']=='#ffffff',c);ok('they are not written into the file',conf()['colors']=={'ink':'#ffffff'} and conf()['avatar_theme'] is True,conf())
ok('the windows get its edges',edge().startswith('ccf6b1c3') and edge('inactive').startswith('666f5a7a'),(edge(),edge('inactive')))
sh(S+' call dot.set_face --name eyes');ok('an avatar without a theme: everything is as before',wait(lambda:near(px('T1',*SUN),a),4) and (edge(),edge('inactive'))==own and get('config.colors')['accent']=='#fac446',(px('T1',*SUN),edge()))
sh(S+' call dot.set_face --name soft_cat');ok('back again',wait(lambda:near(px('T1',*SUN),(255,227,194)),4) and edge().startswith('ccf6b1c3'))
sh('hyprctl reload');sh(MON);ok('a reload of Hyprland keeps them',wait(lambda:edge().startswith('ccf6b1c3'),4),edge())
time.sleep(1);p=[x for x in pids() if ' ui' in open(f'/proc/{x}/cmdline').read().replace('\0',' ')][0];kb=int([l for l in open(f'/proc/{p}/status') if l.startswith('RssShmem')][0].split()[1]);ok('the memory of the wallpaper is given back',kb<4000,f'{kb} kB')
t1=lambda:disp('hl.dsp.focus({ monitor = "T1" })')
t1();time.sleep(.3);sh(S+' call dot.toggle');wait(fan);typ('theme');time.sleep(.5);shot('y_theme');key('Return');ok('typing "theme" at the dot turns it off',wait(lambda:get('config.avatar_theme') is False,4),get('config'));closed()
real=sh('gsettings get org.gnome.desktop.interface color-scheme');sh(S+' call theme.set_dark --on '+('false' if 'dark' in real else 'true'));time.sleep(.6);ok('dark mode of the test stays in the test',sh('gsettings get org.gnome.desktop.interface color-scheme')==real and 'color-scheme' in sh(f'cat {T}/rcfg/glib-2.0/settings/keyfile'),real)
print('     memory, total and peak:',mem())
# the next suite in this lane starts clean
open(F,'w').write('{}');time.sleep(1)
print(f'{sum(R)}/{len(R)}')
