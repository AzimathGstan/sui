# a fake music player and tray program on the private bus
import dbus,dbus.service,sys
from dbus.mainloop.glib import DBusGMainLoop
from gi.repository import GLib
DBusGMainLoop(set_as_default=True);b=dbus.SessionBus();P='org.freedesktop.DBus.Properties'
def log(s): open(sys.argv[1],'a').write(s+'\n')
import time
Q='org.mpris.MediaPlayer2.Player';art=sys.argv[2] if len(sys.argv)>2 else ''
class Pl(dbus.service.Object):
    st='Playing';title='Evening Sand';artist='Ridge Line';ident='Fake player';at=65.0;t0=time.time();len=247.0;art=art
    def pos(s): return s.at+(time.time()-s.t0 if s.st=='Playing' else 0)
    @dbus.service.method(P,in_signature='ss',out_signature='v')
    def Get(s,i,k):
        m={'xesam:title':s.title,'xesam:artist':dbus.Array([s.artist],signature='s')}
        if s.len: m['mpris:length']=dbus.Int64(int(s.len*1e6))
        if s.art: m['mpris:artUrl']='file://'+s.art
        return {'PlaybackStatus':s.st,'Metadata':dbus.Dictionary(m,signature='sv'),'Position':dbus.Int64(int(s.pos()*1e6)),'CanSeek':bool(s.len),'Identity':s.ident,'DesktopEntry':'kitty'}[k]
    def say(s): s.PropertiesChanged(Q,{'PlaybackStatus':s.st},[])
    @dbus.service.method(Q)
    def PlayPause(s): s.at=s.pos();s.t0=time.time();s.st='Paused' if s.st=='Playing' else 'Playing';log('playpause '+s.ident);s.say()
    @dbus.service.method(Q)
    def Next(s): log('next '+s.ident);s.title='Second Song';s.at=0;s.t0=time.time();s.say()
    @dbus.service.method(Q)
    def Previous(s): log('previous '+s.ident)
    @dbus.service.method(Q,in_signature='x')
    def Seek(s,o): s.at=s.pos()+o/1e6;s.t0=time.time();log(f'seek {s.at:.0f}')
    @dbus.service.signal(P,signature='sa{sv}as')
    def PropertiesChanged(s,a,c,i): pass
class It(dbus.service.Object):
    @dbus.service.method(P,in_signature='s',out_signature='a{sv}')
    def GetAll(s,i): return dbus.Dictionary({'Id':'fake','Title':'Fake chat','Status':'Active','IconName':'','Menu':dbus.ObjectPath('/M'),'ItemIsMenu':False},signature='sv')
    @dbus.service.method(P,in_signature='ss',out_signature='v')
    def Get(s,i,k): return dbus.ObjectPath('/M') if k=='Menu' else dbus.Array([dbus.Struct((22,22,dbus.ByteArray(b'\xff\x40\xc0\x60'*484)),signature='iiay')],signature='(iiay)')
    @dbus.service.method('org.kde.StatusNotifierItem',in_signature='ii')
    def Activate(s,x,y): log('activate')
class Me(dbus.service.Object):
    @dbus.service.method('com.canonical.dbusmenu',in_signature='i',out_signature='b')
    def AboutToShow(s,i): return False
    @dbus.service.method('com.canonical.dbusmenu',in_signature='iias',out_signature='u(ia{sv}av)')
    def GetLayout(s,i,d,n):
        it=lambda i,**k: dbus.Struct((dbus.Int32(i),dbus.Dictionary({a.replace('_','-'):v for a,v in k.items()},signature='sv'),dbus.Array([],signature='v')),signature='ia{sv}av',variant_level=1)
        c={0:[it(1,label='_Open'),it(2,type='separator'),it(3,label='Status',children_display='submenu'),it(4,label='Quit')],3:[it(31,label='Away'),it(32,label='Busy',toggle_state=dbus.Int32(1))]}[int(i)]
        return dbus.UInt32(1),dbus.Struct((dbus.Int32(i),dbus.Dictionary({},signature='sv'),dbus.Array(c,signature='v')),signature='ia{sv}av')
    @dbus.service.method('com.canonical.dbusmenu',in_signature='isvu')
    def Event(s,i,e,d,t): log(f'menu {i} {e}')
n=dbus.service.BusName('org.mpris.MediaPlayer2.fake',b);p1=Pl(b,'/org/mpris/MediaPlayer2');
if art:
    b2=dbus.bus.BusConnection(dbus.bus.BUS_SESSION);n2=dbus.service.BusName('org.mpris.MediaPlayer2.other',b2);p2=Pl(b2,'/org/mpris/MediaPlayer2');p2.st='Paused';p2.title='A podcast about lakes';p2.artist='';p2.ident='Other player';p2.len=0;p2.art=''
It(b,'/StatusNotifierItem');Me(b,'/M')
GLib.timeout_add(100,lambda:b.get_object('org.kde.StatusNotifierWatcher','/StatusNotifierWatcher').RegisterStatusNotifierItem('/StatusNotifierItem',dbus_interface='org.kde.StatusNotifierWatcher') and False)
GLib.MainLoop().run()
