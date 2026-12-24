from lib import *
CL='XDG_CACHE_HOME=%s/rcache CLIPHIST_DB_PATH=%s/rcache/clip.db '%(T,T)
for s in ['oldest','a link','fn main() println']: subprocess.run(CL+'cliphist store',shell=True,input=s.encode())
sh(CL+f'cliphist store < "{T}/g1.png"');subprocess.run(CL+'cliphist store',shell=True,input=b'newest text')
ids=[l.split('\t')[0] for l in sh(CL+'cliphist list').splitlines()];print('     newest first:',ids)
disp('hl.dsp.focus({ monitor = "T1" })');vp('m',300,300);time.sleep(.3)
last=lambda:[l for l in open(T+'/rst/sui/actions.log') if 'clipboard.copy' in l][-1].split('"id":')[1].split('}')[0]
bad=0
for r in range(12):
    w=[.02,.1,.3,.6][r%4]
    sh(S+' call dot.open --what clipboard');wait(fan);time.sleep(w)
    key('Down');time.sleep(.2);key('Down');time.sleep(.2);key('Return');wait(lambda:not fan());time.sleep(.3)
    g=last()
    if g!=ids[2]: bad+=1;print('     wrong after',w,'s: got',g,'wanted',ids[2])
ok('two steps down is always the third one',bad==0,bad);print(f'{sum(R)}/{len(R)}')
