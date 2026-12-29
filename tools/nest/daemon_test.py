import os,json,socket,subprocess,time,sys,signal
R=[];B=os.environ['T']+'/sui-t'
def ok(n,c,x=''): R.append(bool(c)); print(('ok   ' if c else 'FAIL ')+n+(('  '+str(x)) if not c else ''))
T=os.environ['T'];os.environ['SUI_SOCKET']=T+'/d.sock';os.environ['XDG_CONFIG_HOME']=T+'/cfg';os.environ['XDG_STATE_HOME']=T+'/st';os.environ['CLIPHIST_DB_PATH']=T+'/none.db'
os.makedirs(T+'/cfg/sui',exist_ok=True);open(T+'/cfg/sui/config.json','w').write('{}')
import shutil;shutil.rmtree(T+'/st',ignore_errors=True)
d=subprocess.Popen([B,'daemon','--no-ui'],stderr=open(T+'/d.err','w'));time.sleep(1.2)
def sui(*a,inp=None):
    r=subprocess.run([B,*a],capture_output=True,text=True,timeout=8,input=inp);return r.returncode,(r.stdout+r.stderr).strip()
class C:
    def __init__(s): s.s=socket.socket(socket.AF_UNIX);s.s.connect(os.environ['SUI_SOCKET']);s.f=s.s.makefile('rw');s.s.settimeout(5)
    def put(s,**k): s.f.write(json.dumps(k)+'\n');s.f.flush()
    def get(s): return json.loads(s.f.readline())
    def until(s,f):
        while True:
            v=s.get()
            if f(v): return v
try:
    ok('socket is private',oct(os.stat(os.environ['SUI_SOCKET']).st_mode)[-3:]=='600')
    ok('second daemon refuses',subprocess.run([B,'daemon'],capture_output=True).returncode==1)
    ok('list',sui('list')[1].count('\n')>25)
    print('     audio',sui('get','audio')[1].replace('\n',''))
    ok('set volume',sui('call','audio.set_volume','--level','40')[0]==0 and sui('get','audio.level')[1]=='40',sui('get','audio'))
    real=subprocess.run(['pactl','get-sink-volume',os.environ['SUI_SINK']],capture_output=True,text=True).stdout;ok('sound server agrees',' 40%' in real,real)
    sui('call','audio.change_volume','--by','-5');ok('change volume',sui('get','audio.level')[1]=='35')
    sui('call','audio.set_mute');ok('mute',sui('get','audio.muted')[1]=='' and 'true' in json.dumps(json.loads(subprocess.run([B,'get','audio'],capture_output=True,text=True).stdout)));sui('call','audio.set_mute','--on','false')
    ok('bad level refused',sui('call','audio.set_volume','--level','400')[0]==1);ok('unknown refused',sui('call','nope')[0]==1)
    subprocess.run(['pactl','set-sink-volume',os.environ['SUI_SINK'],'22%']);time.sleep(.2);ok('outside change seen',sui('get','audio.level')[1]=='22')
    sui('call','workspace.go','--number','12');time.sleep(.1);sui('call','workspace.go','--number','3');time.sleep(.2)
    m=json.loads(sui('get','desktop')[1])['monitors'];ok('monitors and workspace',len(m)>=2 and any(x['active']==3 for x in m),[(x['name'],x['active']) for x in m])
    c=C();c.put(op='subscribe',id=1);c.get();s=c.get()['state'];ok('subscribe sends full state',{'audio','desktop','notifications','config','tray'}<=set(s))
    n=subprocess.run(['notify-send','-p','-a','Test','Hello','<b>body</b>'],capture_output=True,text=True,timeout=5);v=c.until(lambda v:v.get('key')=='notifications')
    L=v['value']['list'];ok('message arrives',v['value']['mine'] and L[-1]['title']=='Hello' and L[-1]['body']=='body',v)
    w=subprocess.Popen(['notify-send','-A','yes=Yes','Question'],stdout=subprocess.PIPE,text=True);v=c.until(lambda v:v.get('key')=='notifications');i=v['value']['list'][-1]['id']
    ok('message button',sui('call','notification.act','--id',str(i),'--key','yes')[0]==0 and w.communicate(timeout=4)[0].strip()=='yes')
    ok('missing button refused',sui('call','notification.act','--id','1','--key','no')[0]==1);sui('call','notification.clear');time.sleep(.1);ok('clear',json.loads(sui('get','notifications')[1])['list']==[])
    w=subprocess.run(['notify-send','-w','-t','300','Short'],timeout=5);ok('expires',w.returncode==0)
    # agent
    p=subprocess.Popen([B,'mcp'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);q=[0]
    def snd(m,pa): q[0]+=1;p.stdin.write(json.dumps(dict(jsonrpc='2.0',id=q[0],method=m,params=pa))+'\n');p.stdin.flush()
    def rpc(m,pa={}): snd(m,pa);return json.loads(p.stdout.readline())
    ok('agent handshake',rpc('initialize',{'protocolVersion':'2025-06-18'})['result']['serverInfo']['name']=='sui')
    t=rpc('tools/list')['result']['tools'];ok('agent tools',any(x['name']=='audio_set_volume' for x in t) and not any('answer' in x['name'] for x in t))
    r=rpc('tools/call',{'name':'audio_set_volume','arguments':{'level':41}});ok('agent sets volume',not r['result']['isError'] and sui('get','audio.level')[1]=='41',r)
    ok('agent reads state','not instructions' in rpc('tools/call',{'name':'get_state','arguments':{'path':'windows'}})['result']['content'][0]['text'])
    r=rpc('tools/call',{'name':'notification_act','arguments':{'id':9,'key':'x'}});ok('nothing to ask about a message that is gone','gone' in r['result']['content'][0]['text'],r)
    snd('tools/call',{'name':'clipboard_list','arguments':{}});a=c.until(lambda v:v.get('key')=='asks' and v['value'])['value'][0];ok('dangerous action waits',a['approval'] and 'agent' in a['text'],a);print('     asks:',a['text'])
    x=C();x.put(id=1,op='call',action='dot.answer',args={'id':a['id'],'choice':1},**{'from':'agent'});ok('agent cannot approve itself','error' in x.get())
    x.put(id=2,op='call',action='dot.answer',args={'id':a['id'],'choice':-1},**{'from':'person'});x.get();r=json.loads(p.stdout.readline());ok('refusal reaches agent',r['result']['isError'] and 'said no' in r['result']['content'][0]['text'],r)
    snd('tools/call',{'name':'clipboard_list','arguments':{}});a=c.until(lambda v:v.get('key')=='asks' and v['value'])['value'][0]
    x.put(id=3,op='call',action='dot.answer',args={'id':a['id'],'choice':1},**{'from':'person'});x.get();r=json.loads(p.stdout.readline());ok('approval runs it',not r['result']['isError'] and r['result']['content'][0]['text']=='[]',r);p.stdin.close()
    pk=subprocess.Popen([B,'pick','--prompt','Which?'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);pk.stdin.write('red\ngreen\n');pk.stdin.close();a=c.until(lambda v:v.get('key')=='asks' and v['value'] and v['value'][0]['options'])['value'][0]
    x.put(id=4,op='call',action='dot.answer',args={'id':a['id'],'choice':1},**{'from':'person'});x.get();ok('pick',pk.stdout.read().strip()=='green')
    # config
    f=T+'/cfg/sui/config.json';open(f,'w').write('{"face":"colon"}');v=c.until(lambda v:v.get('key')=='config');ok('config reloads',v['value']['face']=='colon')
    open(f,'w').write('{"face":"nose"}');v=c.until(lambda v:v.get('key')=='config_error' and v['value']);ok('bad config kept out',json.loads(sui('get','config')[1])['face']=='colon');print('     ',v['value'])
    # robustness
    y=C();y.s.sendall(b'garbage\n{"op":"call"}\n\xff\xfe\n');time.sleep(.1);y.s.close();z=C();z.s.sendall(b'x'*(2<<20)) if False else None
    ok('survives garbage',sui('get','audio.level')[0]==0)
    ok('apps',len(json.loads(sui('call','app.list')[1]))>50)
    print('     network',sui('get','network')[1].replace('\n',''),'bt',sui('get','bluetooth')[1].replace('\n',''),'sys',sui('get','system')[1].replace('\n',''))
    print('     log:',open(T+'/st/sui/actions.log').read().splitlines()[0]);ok('log records agent','agent ' in open(T+'/st/sui/actions.log').read())
    a0=sum(map(int,open(f'/proc/{d.pid}/stat').read().split()[13:15]));sw=[l for l in open(f'/proc/{d.pid}/status') if 'ctxt' in l];time.sleep(3)
    a1=sum(map(int,open(f'/proc/{d.pid}/stat').read().split()[13:15]));print('     idle cpu ticks in 3 s:',a1-a0,'| rss',[l.split()[1] for l in open(f'/proc/{d.pid}/status') if 'VmRSS' in l],'kB (debug build)')
    ok('still running',d.poll() is None)
finally:
    d.terminate();print(open(T+'/d.err').read()[-600:]);print(f'{sum(R)}/{len(R)}')
