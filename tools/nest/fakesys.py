# a pretend NetworkManager and BlueZ on a private system bus. usage: fakesys.py log
import dbus,dbus.service,sys
from dbus.mainloop.glib import DBusGMainLoop
from gi.repository import GLib
DBusGMainLoop(set_as_default=True);b=dbus.SystemBus();P='org.freedesktop.DBus.Properties';OM='org.freedesktop.DBus.ObjectManager'
N='org.freedesktop.NetworkManager';R='/org/freedesktop/NetworkManager';O=dbus.ObjectPath;U=dbus.UInt32
def log(s): open(sys.argv[1],'a').write(s+'\n')
D=lambda d: dbus.Dictionary(d,signature='sv')
ssid=lambda s: dbus.Array(s.encode(),signature='y')
st=dict(on=True,active=1,state=2,wired=False)
#       name,strength,flags,wpa,rsn,saved
aps={1:('Home',82,1,0,0x188,'S1'),2:('Home',55,1,0,0x188,'S1'),3:('Office',64,1,0,0x188,'S2'),4:('Neighbour 5G',71,1,0,0x188,None),5:('Cafe Garden',48,0,0,0,None),6:('Library',33,1,0,0x188,None),7:('Phone of Mei',28,1,0,0x488,None),8:('Campus',90,1,0,0x288,None),9:('圖書館 二樓',44,1,0,0x188,None),10:('A network with quite a long name here',20,1,0,0x188,None)}
conns={'S1':'Home','S2':'Office'};objs={}
class Dev(dbus.service.Object):
    @dbus.service.method(N+'.Device')
    def Disconnect(s): log('disconnect');st.update(active=0);root.PropertiesChanged(N,D({'State':U(40)}),[])
    @dbus.service.method(N+'.Device.Wireless',in_signature='a{sv}')
    def RequestScan(s,o): log('scan')
    @dbus.service.signal(N+'.Device',signature='uuu')
    def StateChanged(s,a,o,r): pass
class Con(dbus.service.Object):
    @dbus.service.method(N+'.Settings.Connection',out_signature='a{sa{sv}}')
    def GetSettings(s): i=s.i;return dbus.Dictionary({'connection':D({'id':conns[i],'type':'802-11-wireless'}),'802-11-wireless':D({'ssid':ssid(conns[i])}),'802-11-wireless-security':D({'key-mgmt':'wpa-psk'}),'ipv4':D({'method':'auto','addresses':dbus.Array([],signature='au')})},signature='sa{sv}')
    @dbus.service.method(N+'.Settings.Connection',in_signature='a{sa{sv}}')
    def Update(s,d): st['pw'+s.i]=str(d['802-11-wireless-security']['psk']);log(f"update {s.i} keeps {sorted(map(str,d))} key-mgmt {d['802-11-wireless-security'].get('key-mgmt')}")
    @dbus.service.method(N+'.Settings.Connection')
    def Delete(s): log('delete '+s.i);conns.pop(s.i,None)
class Act(dbus.service.Object):
    @dbus.service.method(P,in_signature='ss',out_signature='v')
    def Get(s,i,k): return {'State':U(st['state']),'Id':aps.get(st['active'],('',))[0]}[k]
    @dbus.service.method(P,in_signature='s',out_signature='a{sv}')
    def GetAll(s,i): return D({'State':U(st['state']),'Id':aps.get(st['active'],('',))[0],'Type':'802-11-wireless'})
def con(i): o=Con(b,R+'/Settings/'+i);o.i=i;objs[i]=o
def go(ap,good,made=None):
    st.update(state=1)
    def end():
        if good: st.update(active=ap,state=2)
        else: dev.StateChanged(U(120),U(60),U(7));st.update(state=4)
        root.PropertiesChanged(N,D({'State':U(70)}),[])
    GLib.timeout_add(900,lambda:end() and False)
class Root(dbus.service.Object):
    @dbus.service.method(P,in_signature='ss',out_signature='v')
    def Get(s,i,k): return {'WirelessEnabled':st['on'],'PrimaryConnectionType':'802-11-wireless' if st['active'] else '','PrimaryConnection':O(R+'/ActiveConnection/1' if st['active'] else '/'),'ActiveConnections':dbus.Array([O(R+'/ActiveConnection/1')] if st['active'] else [],signature='o')}[k]
    @dbus.service.method(P,in_signature='ssv')
    def Set(s,i,k,v): st['on']=bool(v);log(f'{k} {bool(v)}');s.PropertiesChanged(N,D({k:v}),[])
    @dbus.service.signal(P,signature='sa{sv}as')
    def PropertiesChanged(s,a,c,i): pass
    @dbus.service.method(N,in_signature='ooo',out_signature='o')
    def ActivateConnection(s,c,d,a):
        i=c.rsplit('/',1)[1];log(f'activate {i}');go(int(a.rsplit('/',1)[1]),i=='S1' or st.get('pw'+i)=='correct horse');return O(R+'/ActiveConnection/1')
    @dbus.service.method(N,in_signature='a{sa{sv}}oo',out_signature='oo')
    def AddAndActivateConnection(s,c,d,a):
        n=int(a.rsplit('/',1)[1]);pw=c.get('802-11-wireless-security',{}).get('psk');i=f'N{n}';conns[i]=aps[n][0];con(i) if i not in objs else 0
        log(f'add {aps[n][0]} {"with password" if pw else "open"}');go(n,(aps[n][2]==0) or pw=='correct horse');return O(R+'/Settings/'+i),O(R+'/ActiveConnection/1')
class Om(dbus.service.Object):
    @dbus.service.method(OM,out_signature='a{oa{sa{sv}}}')
    def GetManagedObjects(s):
        o={O(f'{R}/AccessPoint/{i}'):{N+'.AccessPoint':D({'Ssid':ssid(a[0]),'Strength':dbus.Byte(a[1]),'Flags':U(a[2]),'WpaFlags':U(a[3]),'RsnFlags':U(a[4])})} for i,a in aps.items()}
        o[O(R+'/Devices/1')]={N+'.Device':D({'AvailableConnections':dbus.Array([O(R+'/Settings/'+i) for i in conns],signature='o'),'State':U(100)}),N+'.Device.Wireless':D({'ActiveAccessPoint':O(f"{R}/AccessPoint/{st['active']}" if st['active'] else '/'),'AccessPoints':dbus.Array([O(f'{R}/AccessPoint/{i}') for i in aps],signature='o')})}
        return dbus.Dictionary(o,signature='oa{sa{sv}}')
nn=dbus.service.BusName(N,b);root=Root(b,R);dev=Dev(b,R+'/Devices/1');Act(b,R+'/ActiveConnection/1');Om(b,'/org/freedesktop');[con(i) for i in list(conns)]
# ---- BlueZ
B='org.bluez';H='/org/bluez/hci0'
devs={'AA_01':dict(n='WH-1000XM5',i='audio-headset',p=True,c=True,bat=80),'AA_02':dict(n='MX Master 3S',i='input-mouse',p=True,c=False),'AA_03':dict(n='Keychron K3',i='input-keyboard',p=False,c=False,r=-50,new=1),'AA_04':dict(n='Galaxy S24',i='phone',p=False,c=False,r=-70,new=1),'AA_05':dict(n='',i='',p=False,c=False,r=-40,new=1)}
bt=dict(on=True,find=False)
class Bd(dbus.service.Object):
    def ch(s): bz.PropertiesChanged(B+'.Device1',D({'Connected':devs[s.i]['c']}),[])
    @dbus.service.method(B+'.Device1',async_callbacks=('ok','no'),sender_keyword='who')
    def Pair(s,ok,no,who=None):
        log('pair '+s.i)
        def asked(*a): devs[s.i].update(p=True);log('agent answered');ok()
        def bad(e): log(f'agent failed {e}');no(dbus.DBusException('Authentication Failed',name='org.bluez.Error.AuthenticationFailed'))
        if s.i=='AA_04': return GLib.timeout_add(700,lambda:no(dbus.DBusException('Page Timeout',name='org.bluez.Error.ConnectionAttemptFailed')) and False)
        GLib.timeout_add(700,lambda:b.get_object(who,st['agent'],introspect=False).RequestAuthorization(O(H+'/dev_'+s.i),dbus_interface='org.bluez.Agent1',reply_handler=asked,error_handler=bad) and False)
    @dbus.service.method(B+'.Device1',async_callbacks=('ok','no'))
    def Connect(s,ok,no): log('connect '+s.i);GLib.timeout_add(500,lambda:(devs[s.i].update(c=True),s.ch(),ok()) and False)
    @dbus.service.method(B+'.Device1')
    def Disconnect(s): log('disconnect '+s.i);devs[s.i].update(c=False);s.ch()
    @dbus.service.method(P,in_signature='ssv')
    def Set(s,i,k,v): log(f'{k} {s.i}')
class Ba(dbus.service.Object):
    @dbus.service.method(B+'.Adapter1')
    def StartDiscovery(s): bt['find']=True;log('find on')
    @dbus.service.method(B+'.Adapter1')
    def StopDiscovery(s): bt['find']=False;log('find off')
    @dbus.service.method(P,in_signature='ssv')
    def Set(s,i,k,v): bt['on']=bool(v);log(f'bt {bool(v)}');s.PropertiesChanged(i,D({k:v}),[])
    @dbus.service.signal(P,signature='sa{sv}as')
    def PropertiesChanged(s,a,c,i): pass
class Bm(dbus.service.Object):
    @dbus.service.method('org.bluez.AgentManager1',in_signature='os')
    def RegisterAgent(s,o,c): st['agent']=o;log('agent '+c)
class Bo(dbus.service.Object):
    @dbus.service.method(OM,out_signature='a{oa{sa{sv}}}')
    def GetManagedObjects(s):
        o={O(H):{B+'.Adapter1':D({'Powered':bt['on']})}}
        for k,d in devs.items():
            if d.get('new') and not bt['find'] and not d['p']: continue
            q={'Address':k.replace('_',':'),'Alias':d['n'] or k,'Paired':d['p'],'Connected':d['c'],'Icon':d['i']}
            if d['n']: q['Name']=d['n']
            if 'r' in d: q['RSSI']=dbus.Int16(d['r'])
            o[O(H+'/dev_'+k)]={B+'.Device1':D(q)}
            if 'bat' in d and d['c']: o[O(H+'/dev_'+k)][B+'.Battery1']=D({'Percentage':dbus.Byte(d['bat'])})
        return dbus.Dictionary(o,signature='oa{sa{sv}}')
nb=dbus.service.BusName(B,b);bz=Ba(b,H);Bm(b,'/org/bluez');Bo(b,'/')
for k in devs: x=Bd(b,H+'/dev_'+k);x.i=k;objs[k]=x
open(sys.argv[1],'w').close();print('ready',flush=True);GLib.MainLoop().run()
