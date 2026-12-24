#!/usr/bin/env python3
"""record.py SECONDS OUT.csv name=pid ... : once a second, log CPU ms, wakeups and GPU ms used in that second; memory (PSS) every 5 s. Read-only."""
import csv, os, sys, time
secs, out = float(sys.argv[1]), sys.argv[2]
EV = int(os.environ.get("MEM_EVERY", 5)); T = os.sysconf("SC_CLK_TCK")
P = {n: int(p) for n, p in (a.split("=") for a in sys.argv[3:])}
def cpu(p):
    ns = 0
    for t in os.listdir(f"/proc/{p}/task"):          # schedstat: exact ns on CPU, per thread
        try: ns += int(open(f"/proc/{p}/task/{t}/schedstat").read().split()[0])
        except OSError: pass
    return ns / 1e6
def wake(p):
    n = 0
    for t in os.listdir(f"/proc/{p}/task"):
        try: n += sum(int(l.split()[1]) for l in open(f"/proc/{p}/task/{t}/status") if l.startswith("voluntary"))
        except OSError: pass
    return n
def gpu(p):
    seen = {}
    for f in os.listdir(f"/proc/{p}/fdinfo"):
        try: d = dict(l.split(":", 1) for l in open(f"/proc/{p}/fdinfo/{f}") if ":" in l)
        except OSError: continue
        if "drm-client-id" in d: seen[d.get("drm-pdev", ""), d["drm-client-id"]] = sum(int(v.split()[0]) for k, v in d.items() if k.startswith("drm-engine-") and v.strip().endswith("ns"))
    return sum(seen.values()) / 1e6
def pss(p): return next(int(l.split()[1]) for l in open(f"/proc/{p}/smaps_rollup") if l.startswith("Pss:")) / 1024
def snap(): return {n: (cpu(p), wake(p), gpu(p)) for n, p in P.items()}
with open(out, "w", newline="") as fh:
    w = csv.writer(fh); w.writerow("t name cpu_ms wakeups gpu_ms pss_mb".split())
    t0 = tp = time.monotonic(); prev = snap(); k = 0; mem = {}
    while tp - t0 < secs:
        k += 1; time.sleep(max(0, t0 + k - time.monotonic()))
        try: cur = snap()
        except FileNotFoundError as e: print("a program exited:", e); break
        now = time.monotonic(); dt = now - tp
        if k % EV == 1 % EV: mem = {n: pss(p) for n, p in P.items()}
        for n in P:
            c, v, g = (max(0, b - a) / dt for a, b in zip(prev[n], cur[n]))
            w.writerow([f"{now-t0:.1f}", n, f"{c:.2f}", f"{v:.1f}", f"{g:.2f}", f"{mem[n]:.1f}"])
        fh.flush(); prev, tp = cur, now
