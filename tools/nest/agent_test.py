from lib import *
p=subprocess.Popen([S,'mcp'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def rpc(i,m,**k): p.stdin.write(json.dumps(dict(jsonrpc='2.0',id=i,method=m,params=k))+'\n');p.stdin.flush()
rpc(1,'initialize',protocolVersion='2025-06-18',capabilities={},clientInfo=dict(name='t',version='1'));p.stdout.readline()
rpc(2,'tools/list');t=[x['name'] for x in json.loads(p.stdout.readline())['result']['tools']];print('     tools:',t);ok('no tool for the password','unlock' not in ' '.join(t))
rpc(3,'tools/call',name='clipboard_list',arguments={})
ok('an agent has to ask before reading the clipboard',wait(lambda:any(a.get('approval') for a in (get('asks') or [])),3),get('asks'));time.sleep(.6);shot('a1')
sh(S+' call dot.toggle') if not fan() else 0;wait(fan);time.sleep(.5);shot('a2');key('Return');r=p.stdout.readline();ok('Enter means Deny','copied thing' not in r,r[:300]);time.sleep(.3);closed()
# The question names what the agent wants to touch, and what has no name is not asked about.
def tell(n,**a): rpc(9,'tools/call',name=n,arguments=a)
def out(): r=json.loads(p.stdout.readline())['result'];return r['content'][0]['text']
asks=lambda:get('asks') if isinstance(get('asks'),list) else []
def card(n,**a): tell(n,**a);wait(asks,4);return (asks() or [{'text':''}])[0]['text']
def reply(c): sh(f"{S} call dot.answer --id {asks()[0]['id']} --choice {c}");r=out();wait(lambda:not asks());time.sleep(.3);return r
def says(n,want,c,**a): t=card(n,**a);ok(f'{n}: {want}',want in t,t);return reply(c) if t else out()
def note(title,old,*acts): return int(sh("DBUS_SESSION_BUS_ADDRESS=$(cat $T/bus.txt) busctl --user call org.freedesktop.Notifications /org/freedesktop/Notifications org.freedesktop.Notifications Notify 'susssasa{sv}i' Chat %d '' '%s' Dinner %d %s 0 0"%(old,title,len(acts),' '.join(acts))).split()[-1])
i=note('Mei “invites” you',0,'yes','Accept');wait(lambda:'invites' in str(get('notifications.list')));r=says('notification_act',"press “Accept” on the message “Mei 'invites' you” from “Chat”",-1,id=i,key='yes');ok('and no is no','said no' in r,r)
card('notification_act',id=i,key='yes');time.sleep(.5);shot('a3');note('Another thing',i,'yes','Pay');wait(lambda:'Another thing' in str(get('notifications.list')));r=reply(1);ok('a yes does not count for a message that changed','changed' in r,r)
tell('notification_act',id=i,key='nope');r=out();ok('no question about a button that is not there','no such button' in r and not asks(),r);sh(S+' call notification.clear')
open(T+'/fake.log','w').close();f=bus(f'exec python3 {T}/fake.py {T}/fake.log');wait(lambda:get('tray'),4);item=get('tray')[0]['item'];L=lambda:open(T+'/fake.log').read()
r=says('tray_click','choose “Status: Away” in the menu of “Fake chat”',-1,item=item,id=31);ok('a refused entry is not used','menu 31' not in L(),L())
says('tray_click','choose “Quit” in the menu of “Fake chat”',1,item=item,id=4);ok('an allowed one is',wait(lambda:'menu 4 clicked' in L()),L())
tell('tray_click',item=item,id=77);r=out();ok('no question about an entry that is not there','no such entry' in r and not asks(),r);f.terminate()
d=json.loads(sh(S+' call bluetooth.list'))[0];says('bluetooth_disconnect' if d['connected'] else 'bluetooth_connect',f"“{d['name']}”",-1,address=d['address'])
tell('bluetooth_connect',address='00:00:00:00:00:00');r=out();ok('no question about a stranger','out of range' in r and not asks(),r)
CL=f'XDG_CACHE_HOME={T}/rcache CLIPHIST_DB_PATH={T}/rcache/clip.db cliphist ';subprocess.run(CL+'store',shell=True,input=b'a copied line that goes on for much longer than the card has room for')
n=sh(CL+'list').splitlines()[0].split('\t')[0];card('clipboard_delete',id=int(n));ok('clipboard_delete: the start of the text','forget the copied text “a copied line that goes on' in asks()[0]['text'] and '…”' in asks()[0]['text'],asks());time.sleep(.5);shot('a4')
# What an agent may read while a question or a password prompt is open.
q=subprocess.Popen([S,'mcp'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def see(path): q.stdin.write(json.dumps(dict(jsonrpc='2.0',id=1,method='tools/call',params=dict(name='get_state',arguments=dict(path=path))))+'\n');q.stdin.flush();return json.loads(q.stdout.readline())['result']['content'][0]['text']
ok('an agent cannot read the question, which shows a copied text','copied line' not in see('') and 'cannot see' in see('asks') and 'cannot see' in see('asks.0.text'));reply(-1)
pol=subprocess.Popen(['busctl','--address=unix:path='+T+'/sys.sock','--timeout=200','call','org.freedesktop.PolicyKit1','/org/freedesktop/PolicyKit1/Authority','t.t','Ask','su','Authentication is required to install software',str(os.getuid())],stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
ok('a password prompt is open',wait(lambda:'install' in str(get('unlock')),4),get('unlock'));w=see('')
ok('an agent sees nothing of it','install software' not in w and '"unlock"' not in w and 'cannot see' in see('unlock') and 'cannot see' in see('unlock.program'),w)
ok('but still the rest','"windows"' in w and '"audio"' in w and 'cannot' not in see('audio.level'),w);wait(fan);key('Escape');pol.wait(8);q.terminate();p.terminate()
