from lib import *
p=subprocess.Popen([S,'mcp'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def rpc(i,m,**k): p.stdin.write(json.dumps(dict(jsonrpc='2.0',id=i,method=m,params=k))+'\n');p.stdin.flush()
rpc(1,'initialize',protocolVersion='2025-06-18',capabilities={},clientInfo=dict(name='t',version='1'));p.stdout.readline()
rpc(2,'tools/list');t=[x['name'] for x in json.loads(p.stdout.readline())['result']['tools']];print('     tools:',t);ok('no tool for the password','unlock' not in ' '.join(t))
rpc(3,'tools/call',name='clipboard_list',arguments={})
ok('an agent has to ask before reading the clipboard',wait(lambda:any(a.get('approval') for a in (get('asks') or [])),3),get('asks'));time.sleep(.6);shot('a1')
sh(S+' call dot.toggle') if not fan() else 0;wait(fan);time.sleep(.5);shot('a2');key('Return');r=p.stdout.readline();ok('Enter means Deny','copied thing' not in r,r[:300]);time.sleep(.3);closed();p.terminate()
