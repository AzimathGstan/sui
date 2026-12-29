from lib import *
import socket
def log(): return [json.loads(l) for l in open(T+'/claude.log')] if os.path.exists(T+'/claude.log') else []
if os.path.exists(T+'/claude.log'): os.remove(T+'/claude.log')
def cfg(**k): open(T+'/rcfg/sui/config.json','w').write(json.dumps(k));time.sleep(.6)
alive=lambda p: os.path.exists(f'/proc/{p}') and ' Z ' not in open(f'/proc/{p}/stat').read()
disp('hl.dsp.focus({ monitor = "T1" })');vp('m',300,300);cfg(face='soft_cat');ok('sui found the program',get('chat') is True)
sh(S+' call dot.toggle');wait(fan);time.sleep(.6);shot('c0');typ('why do cats purr');time.sleep(.5);shot('c1');ok('typing alone asks nobody',not log())
key('Return');ok('Enter asks',wait(lambda:len(log())==1),log());time.sleep(.7);shot('c2');a=log()[0]
ok('the question is not in the list of programs','why do cats' not in ' '.join(a['args']) and a['q']=='why do cats purr',a)
ok('it starts lean','--safe-mode' in a['args'] and a['args'][a['args'].index('--tools')+1]=='' and '--no-session-persistence' in a['args'],a['args'])
ok('it does not think it runs inside another one',not [k for k in a['env'] if k not in('CLAUDE_CODE_OAUTH_TOKEN','CLAUDE_CONFIG_DIR')],a['env'])
time.sleep(.75);shot('c3');time.sleep(1.5);shot('c4');ok('it ends after the answer',wait(lambda:not alive(a['pid'])));time.sleep(3);ok('the answer stays to be read',fan())
typ('and you?');key('Return');ok('a second question',wait(lambda:len(log())==2));b=log()[1]['q'];ok('brings along what was said, without the emoji','I do it too\n' in b and 'Person: why do cats purr' in b and b.endswith('and you?') and '\U0001f43e' not in b,b)
p=log()[1]['pid'];time.sleep(.3);key('Escape');closed();ok('closing stops it',wait(lambda:not alive(p),1.0))
sh(S+' call dot.toggle');wait(fan);typ('is it broken');key('Return');time.sleep(2);shot('c5');ok('a missing login keeps the card',fan())
typ('something long');key('Return');wait(lambda:len(log())==4);ok('what failed is not told as said','Person' not in log()[3]['q'],log()[3]['q']);ok('a very long one is cut off',wait(lambda:not alive(log()[3]['pid']),8));time.sleep(.6);shot('c6')
typ('first one');key('Return');wait(lambda:len(log())==5);time.sleep(.2);typ('second one');key('Return');ok('a new question ends the one before',wait(lambda:len(log())==6) and wait(lambda:not alive(log()[4]['pid']),1) and alive(log()[5]['pid']));time.sleep(2.6);shot('c7');key('Escape');closed()
w=sh(f'cat {T}/rst/sui/actions.log');ok('nothing that was said is written down','cats purr' not in w and 'long' not in w,w[-300:])
s=socket.socket(socket.AF_UNIX);s.connect(T+'/r.sock');s.sendall(b'{"id":7,"op":"chat","text":"hello there"}\n');wait(lambda:len(log())==7);s.close();ok('who asked and left is not waited for',wait(lambda:not alive(log()[6]['pid']),1.0))
for f in('eyes','cat','black_cat','curled_cat'): cfg(face=f);sh(S+' call dot.toggle');wait(fan);typ('hello you');time.sleep(.6);shot('p_'+f);key('Escape','Escape');closed();time.sleep(.3)
cfg();n=len(log());sh(S+' call dot.toggle');wait(fan);typ('set the volume to 33');key('Return');ok('a plain request is done by sui itself',wait(lambda:lvl()==33) and len(log())==n,lvl());closed()
cfg(chat='');ok('an empty name switches it off',get('chat') is False);n=len(log());W=lambda:open(T+'/opened.log').read() if os.path.exists(T+'/opened.log') else '';w=W();sh(S+' call dot.toggle');wait(fan);typ('zzz qqq');key('Return');time.sleep(.8);ok('then it is a web search as before',len(log())==n and wait(lambda:'zzz' in W()[len(w):]),W());closed()
cfg()
