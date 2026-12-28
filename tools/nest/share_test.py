# what a program may see of the screen, asked by the real part of Hyprland that shares it, and the message after a screenshot
from lib import *
A=open(T+'/bus.txt').read().strip();E=dict(os.environ,DBUS_SESSION_BUS_ADDRESS=A,XDG_CONFIG_HOME=T+'/rcfg',XDG_CURRENT_DESKTOP='Hyprland',PATH=T+'/stub:'+os.environ['PATH'])
def stub(n,s): open(f'{T}/stub/{n}','w').write('#!/bin/sh\n'+s+'\n');os.chmod(f'{T}/stub/{n}',0o755)
os.makedirs(T+'/rst',exist_ok=True);P=T+'/rst/pics';stub('xdg-user-dir',f'echo {P}');stub('swappy',f'echo "$@" > {T}/rst/edit.txt; test -s "$2" && echo there >> {T}/rst/edit.txt');stub('hyprland-share-picker',f'echo plain "$@" >> {T}/rst/plain.txt')
rows=lambda:next((a for a in get('asks') if not a['approval']),None)
disp('hl.dsp.focus({ monitor = "T1" })');vp('m',300,300)
sh(f'hyprctl dispatch \'hl.dsp.exec_cmd("kitty --class demo -T Holiday sh -c \\"sleep 100\\"")\'');wait(lambda:'demo' in hc('clients'),6);time.sleep(.4)
# by hand first: what the picker prints
def pick(*a,w='7[HC>]demo[HT>]Holiday[HE>]0[HA>]',s=None): return subprocess.Popen([S,*a],env={**E,'XDPH_WINDOW_SHARING_LIST':w,**({'SUI_SOCKET':s} if s else {})},stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
def end(p,t=5):
    try: return p.communicate(timeout=t)[0].strip(),p.returncode
    except subprocess.TimeoutExpired: p.kill();return 'still waiting',9
def up(): r=wait(lambda:fan() and rows());time.sleep(.45);return r
p=pick();ok('the question opens at the dot',up(),get('asks'));r=rows() or {};shot('g1')
ok('screens by their place, an area, and the windows',r.get('options')==['Left screen','Right screen','Choose an area','demo: Holiday'] and r.get('tick'),r)
key('Return');v=end(p);ok('Enter shares the first screen',v==('[SELECTION]/screen:T1',0),v);ok('and the dot folds away',wait(lambda:not fan()))
p=pick();up();[subprocess.run(['wtype','-M','alt','-k','s','-m','alt']) for _ in range(3)];time.sleep(.2);shot('g2');key('space');v=end(p);ok('Alt + S and Space choose the window, with the left hand',v==('[SELECTION]/window:7',0),v)
p=pick();up();key('Up');time.sleep(.2);key('Return');time.sleep(.3);shot('g3');ok('the last line is a box to tick',fan() and p.poll() is None);key('Down','Down');key('Return');v=end(p);ok('ticked, it is remembered',v==('[SELECTION]r/screen:T2',0),v)
p=pick('--allow-token');up();ok('no box when the settings allow it already',rows() and not rows()['tick'],rows());key('Return');v=end(p);ok('and it is always remembered',v==('[SELECTION]r/screen:T1',0),v)
p=pick();up();typ('hol');time.sleep(.3);key('Return');v=end(p);ok('typing finds a window',v==('[SELECTION]/window:7',0),v)
p=pick();up();key('Escape');v=end(p);ok('Escape shares nothing',v==('',1) and not get('asks'),v)
p=pick();up();vp('m',300,300,'l');v=end(p);ok('nor does a click elsewhere',v==('',1),v)
p=pick();up();p.kill();ok('a picker that dies takes its question along',wait(lambda:not fan() and not get('asks')))
def area(): wait(lambda:sh(f'pgrep -x slurp | xargs -rI@ sh -c "tr \'\\0\' \'\\n\' < /proc/@/environ | grep -x WAYLAND_DISPLAY={os.environ["WAYLAND_DISPLAY"]}"'));time.sleep(.25);vp('m',200,150,'w',60,'d','g',520,350,200,'u')
p=pick();up();key('Down','Down');key('Return');area();v=end(p);m=re.fullmatch(r'\[SELECTION\]/region:T1@(\d+),(\d+),(\d+),(\d+)',v[0]);ok('an area is drawn with the mouse',m and all(abs(int(a)-b)<6 for a,b in zip(m.groups(),(200,150,320,200))),v)
v=end(pick('--allow-token',s=T+'/none.sock'));ok('without sui the plain window comes',v[1]==0 and 'plain --allow-token' in open(T+'/rst/plain.txt').read(),v)
# the real thing
os.makedirs(T+'/rcfg/hypr',exist_ok=True);open(T+'/rcfg/hypr/xdph.conf','w').write(f'screencopy {{\n    custom_picker_binary = {S}\n}}\n')
x=subprocess.Popen(['/usr/lib/xdg-desktop-portal-hyprland'],env={**E,'SUI_SOCKET':T+'/r.sock'},stdout=open(T+'/rst/xdph.txt','w'),stderr=subprocess.STDOUT)
ASK="""import dbus,os,sys
n=str(os.getpid())
b=dbus.SessionBus();o=b.get_object('org.freedesktop.impl.portal.desktop.hyprland','/org/freedesktop/portal/desktop');i=dbus.Interface(o,'org.freedesktop.impl.portal.ScreenCast')
D=lambda **k:dbus.Dictionary(k,signature='sv');h=dbus.ObjectPath('/org/freedesktop/portal/desktop/request/a/r'+n);s=dbus.ObjectPath('/org/freedesktop/portal/desktop/session/a/s'+n)
i.CreateSession(h,s,'demo',D());r=i.SelectSources(h,s,'demo',D(types=dbus.UInt32(3),multiple=False,persist_mode=dbus.UInt32(2)),timeout=60)
if r[0]: print('refused');sys.exit()
r=i.Start(h,s,'demo','',D(),timeout=20);t=r[1].get('streams',[]);print(int(r[0]),[tuple(map(int,x[1].get('size',()))) for x in t],int(r[1].get('persist_mode',0)))
"""
def cast(): return subprocess.Popen(['python3','-c',ASK],env=E,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
name=lambda:'hyprland' in sh(f'busctl --address={A} list');ok('the part that shares the screen runs',wait(name,6),open(T+'/rst/xdph.txt').read()[-300:])
c=cast();ok('it asks through sui',up(),get('asks'));r=rows() or {};shot('g4');ok('with the real window',any('Holiday' in o for o in r.get('options',[])),r);key('Down');key('Return');v=end(c,10);ok('and shares the screen that was chosen',v[0].startswith('0 [(800, 1280)]'),(v,open(T+'/rst/xdph.txt').read()[-300:]))
c=cast();up();typ('holi');time.sleep(.3);key('Return');v=end(c,10);ok('or the window',v[0].startswith('0 [(') and '800, 1280' not in v[0],(v,c.stderr.read()[-200:] if not c.stderr.closed else '',open(T+'/rst/xdph.txt').read()[-300:]))
c=cast();up();key('Escape');v=end(c,10);ok('or nothing',v[0]=='refused',v);x.terminate()
# after a screenshot
def snap(): sh(S+' call screen.capture');area();r=wait(lambda:any(n['app']=='Screenshot' for n in get('notifications.list')),4);time.sleep(.7);return r
note=lambda:next((n for n in get('notifications.list') if n['app']=='Screenshot'),{})
closed();ok('a screenshot shows itself',snap(),get('notifications'));n=note();f=n.get('icon','');shot('g5')
ok('with its picture, its size and what to do',n.get('picture') and re.match(r'3[12]\d × (19|20)\d',n.get('body','')) and [a['label'] for a in n['actions']]==['Edit','Save'],n)
ok('it is on the clipboard',sh('wl-paste -l')=='image/png')
sh(f"{S} call notification.act --id {n.get('id')} --key save");ok('Save puts it with the pictures',wait(lambda:os.path.isdir(P+'/Screenshots') and any(x.endswith('.png') for x in os.listdir(P+'/Screenshots'))));ok('and says so',wait(lambda:'saved' in note().get('title','')),note());time.sleep(.6);shot('g6');ok('the temporary file is gone',f and wait(lambda:not os.path.exists(f)),f)
sh(S+' call notification.clear');snap();sh(f"{S} call notification.act --id {note().get('id')} --key edit");ok('Edit opens the drawing program',wait(lambda:'there' in (open(T+'/rst/edit.txt').read() if os.path.exists(T+'/rst/edit.txt') else '')))
sh(S+' call notification.clear');snap();f=note().get('icon','');sh(f"{S} call notification.close --id {note().get('id')}");ok('Dismiss leaves nothing behind',f and wait(lambda:not os.path.exists(f)),f)
for n in('xdg-user-dir','swappy','hyprland-share-picker'): os.remove(f'{T}/stub/{n}')
sh('hyprctl dispatch \'hl.dsp.window.close({ window = "class:demo" })\'')
ok('still one of each running',len(sh(f'pgrep -f "{T}/sui-t (daemon|ui)"').split())==2)
print(f'{sum(R)}/{len(R)}')
