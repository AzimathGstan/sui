# a pretend polkit and its helper on the private system bus
import dbus,dbus.service,sys,os,socket,threading,time
from dbus.mainloop.glib import DBusGMainLoop
from gi.repository import GLib
DBusGMainLoop(set_as_default=True);b=dbus.SystemBus();T=os.environ['T'];N='org.freedesktop.PolicyKit1';A=N+'.Authority'
def log(s): open(T+'/pol.log','a').write(s+'\n')
st=dict(agent=None,held=os.path.exists(T+'/pol.held'),n=0)
class E(dbus.DBusException): _dbus_error_name=N+'.Error.Failed'
class Au(dbus.service.Object):
    @dbus.service.method(A,in_signature='(sa{sv})ss',sender_keyword='who')
    def RegisterAuthenticationAgent(s,sub,loc,path,who=None):
        if st['held']: log('register refused');raise E('An authentication agent already exists for the given subject')
        st['agent']=(who,path);log(f'register {sub[0]} {dict(sub[1])} {loc}')
    @dbus.service.method('t.t',in_signature='su',out_signature='s',async_callbacks=('ok','no'))
    def Ask(s,text,uid,ok,no):
        st['n']+=1;c=f"cookie-{st['n']}";t=time.time()
        D=lambda d: dbus.Dictionary(d,signature='sv')
        b.get_object(st['agent'][0],st['agent'][1],introspect=False).BeginAuthentication('org.test',text,'',dbus.Dictionary({'polkit.subject-pid':str(os.getpid())},signature='ss'),c,dbus.Array([dbus.Struct(('unix-user',D({'uid':dbus.UInt32(uid)})),signature='sa{sv}')],signature='(sa{sv})'),
            dbus_interface=N+'.AuthenticationAgent',timeout=200,reply_handler=lambda:ok(f'answered {time.time()-t:.1f}'),error_handler=lambda e:ok(f'{e.get_dbus_name()} {time.time()-t:.1f}'))
    @dbus.service.method('t.t')
    def Cancel(s): b.get_object(st['agent'][0],st['agent'][1],introspect=False).CancelAuthentication(f"cookie-{st['n']}",dbus_interface=N+'.AuthenticationAgent',reply_handler=lambda:0,error_handler=lambda e:log(str(e)))
    @dbus.service.method('t.t')
    def Release(s): st['held']=False
n=dbus.service.BusName(N,b);Au(b,'/org/freedesktop/PolicyKit1/Authority')
p=T+'/helper.sock'
try: os.unlink(p)
except OSError: pass
v=socket.socket(socket.AF_UNIX);v.bind(p);v.listen(5)
def one(c):
    f=c.makefile('rw');u=f.readline().strip();k=f.readline().strip();f.write('PAM_PROMPT_ECHO_OFF Password: \n');f.flush();pw=f.readline().rstrip('\n');time.sleep(.6)
    good=pw=='correct horse';log(f'helper {u} {k} {"right" if good else "wrong" if pw else "nothing"}')
    if pw=='locked': f.write('PAM_ERROR_MSG The account is locked due to 3 failed logins.\\n(9 minutes left to unlock)\n')
    f.write('SUCCESS\n' if good else 'FAILURE\n');f.flush();c.close()
def serve():
    while True: c,_=v.accept();threading.Thread(target=one,args=(c,),daemon=True).start()
threading.Thread(target=serve,daemon=True).start()
GLib.MainLoop().run()
