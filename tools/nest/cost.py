from lib import *
def pids(): return [int(x) for x in sh('pgrep -f "nest/sui-t (daemon|ui)"').split() if open(f'/proc/{x}/comm').read().strip()=="sui-t"]
def mem():
    o=[]
    for p in pids():
        s={l.split(':')[0]:l.split()[1] for l in open(f'/proc/{p}/status') if l.startswith(('VmRSS','VmHWM','VmSwap','RssAnon','RssFile','RssShmem'))}
        o.append((open(f'/proc/{p}/cmdline').read().split('\0')[1],*(round(int(s[k])/1024,1) for k in('VmRSS','VmSwap','VmHWM','RssAnon','RssFile','RssShmem'))))
    return o
def cpu(): return sum(int(open(f'/proc/{p}/task/{t}/schedstat').read().split()[0]) for p in pids() for t in os.listdir(f'/proc/{p}/task'))/1e9
def sample(n,s=14):
    a=cpu();time.sleep(s);print(f'     {n}: {(cpu()-a)/s*100:.3f}% of one core')
def show(n): m=mem();print(f'     {n}: total {sum(x[1]+x[2] for x in m):.1f} MB, peak {sum(x[3] for x in m):.1f}',[x[:4] for x in m]);return m
