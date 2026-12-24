# another program that already owns the messages, like ii does
import dbus,dbus.service,sys
from dbus.mainloop.glib import DBusGMainLoop
from gi.repository import GLib
DBusGMainLoop(set_as_default=True);b=dbus.SessionBus();N='org.freedesktop.Notifications'
class S(dbus.service.Object):
    n=40
    @dbus.service.method(N,in_signature='susssasa{sv}i',out_signature='u')
    def Notify(s,a,r,i,t,o,c,h,m): s.n=r or s.n+1;return dbus.UInt32(s.n)
    @dbus.service.method(N,in_signature='u')
    def CloseNotification(s,i): open(sys.argv[1],'a').write(f'closed {i}\n');s.NotificationClosed(i,3)
    @dbus.service.method(N,out_signature='as')
    def GetCapabilities(s): return ['body','actions']
    @dbus.service.method(N,out_signature='ssss')
    def GetServerInformation(s): return 'other','x','1','1.2'
    @dbus.service.signal(N,signature='uu')
    def NotificationClosed(s,i,r): pass
open(sys.argv[1],'w').close();n=dbus.service.BusName(N,b);S(b,'/org/freedesktop/Notifications');print('ready',flush=True);GLib.MainLoop().run()
