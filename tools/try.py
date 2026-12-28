#!/usr/bin/env python3
"""Tries sui on your real desktop, one thing after another, and writes down what you think of it.

    python3 tools/try.py              what is still open
    python3 tools/try.py --list       every step and its answer so far
    python3 tools/try.py theme clock  only these, also if they are done

It stops whenever you like and goes on from there next time. Nothing is sent anywhere: the answers stay in
~/.local/state/sui/feedback.md on this computer. Passwords go to sui, never to this script."""
import json, os, re, shutil, subprocess, sys, termios, time

HERE = os.path.dirname(os.path.abspath(__file__))
SUI = os.environ.get('SUI_BIN') or os.path.join(HERE, '../target/release/sui')
DIR = os.path.join(os.environ.get('XDG_STATE_HOME') or os.path.expanduser('~/.local/state'), 'sui')
CONF = os.path.join(os.environ.get('XDG_CONFIG_HOME') or os.path.expanduser('~/.config'), 'hypr/xdph.conf')
SAVE, REPORT = os.path.join(DIR, 'feedback.json'), os.path.join(DIR, 'feedback.md')
WORDS = {'1': 'works', '2': 'problem', '3': 'later'}


def run(*a, t=20):
    try:
        r = subprocess.run(a, capture_output=True, text=True, timeout=t)
        return r.returncode, r.stdout.strip(), r.stderr.strip()
    except subprocess.TimeoutExpired: return 'no answer in time', '', ''
    except FileNotFoundError: return f'{a[0]} is not installed', '', ''
def call(action, /, **args): return run(SUI, 'call', action, *(x for k, v in args.items() for x in (f'--{k}', json.dumps(v) if isinstance(v, bool) else str(v))))
def get(path):
    try: return json.loads(run(SUI, 'get', path)[1])
    except ValueError: return None
def until(f, s):
    end = time.time() + s
    while time.time() < end:
        r = f()
        if r: return r
        time.sleep(.3)
def card(done, s=65):
    """Waits for a password card to be answered: True, or what happened instead. A closed card ends the wait at once."""
    seen = gone = None; end = time.time() + s
    while time.time() < end:
        if r := done(): return r
        if get('unlock'): seen, gone = True, None
        elif seen:
            gone = gone or time.time()
            # A moment of patience: the answer may still be on its way.
            if time.time() - gone > 2.5: raise Closed('the card was closed without an answer')
        elif time.time() > end - s + 8: raise Closed('no card came')
        time.sleep(.3)
    raise Closed('no answer in time')
def pids(name): return run('pgrep', '-u', str(os.getuid()), '-x', name)[1].split()
def age(pid):
    """Seconds since a program started."""
    try: return int(run('ps', '-o', 'etimes=', '-p', pid)[1])
    except ValueError: return 0


# Each step does its thing and gives back what a computer can see of the result. `Later` means it cannot be tried now.
class Later(Exception): pass
class Closed(Exception): pass

def password():
    bad = sum(l.rstrip().endswith('V') for l in run('faillock', '--user', os.environ.get('USER', ''))[1].splitlines())
    if bad: raise Later(f'{bad} wrong password(s) are already counted on this computer. Try again in a quarter of an hour, so that your account is not locked.')
    # Without the last word it would ask here in the terminal when no card comes.
    r = run('pkexec', '--disable-internal-agent', 'true', t=100)[0]
    return {0: 'accepted', 126: 'refused or closed', 127: 'not allowed, or no program shows password cards'}.get(r, str(r))

def keyring():
    try: import dbus
    except ImportError: raise Later('this step needs python-dbus')
    S = 'org.freedesktop.secrets'
    try:
        b = dbus.SessionBus(); I = lambda p, i: dbus.Interface(b.get_object(S, p), i)
        svc = I('/org/freedesktop/secrets', 'org.freedesktop.Secret.Service')
        path, prompt = svc.CreateCollection(dbus.Dictionary({'org.freedesktop.Secret.Collection.Label': 'sui test'}, signature='sv'), '')
    except dbus.DBusException as e: raise Later(f'the keyring does not answer: {e.get_dbus_name()}')
    prop = lambda p, i, n: I(p, 'org.freedesktop.DBus.Properties').Get(i, n)
    every = lambda: {str(p) for p in prop('/org/freedesktop/secrets', 'org.freedesktop.Secret.Service', 'Collections')}
    had = every(); show = lambda p: str(p) != '/' and I(p, 'org.freedesktop.Secret.Prompt').Prompt('')
    new = str(path)
    try:
        if new == '/':
            show(prompt)
            try: new = card(lambda: next(iter(every() - had), None))
            except Closed as e: return f'no keyring was made: {e}'
        locked = lambda: bool(prop(new, 'org.freedesktop.Secret.Collection', 'Locked'))
        svc.Lock([dbus.ObjectPath(new)]); time.sleep(.6)
        if not locked(): return 'made, but it could not be locked again'
        print('     Made and locked. A second card comes now: type the same password once more, to open it.')
        show(svc.Unlock([dbus.ObjectPath(new)])[1])
        try: card(lambda: not locked()); return 'made, locked and opened again'
        except Closed as e: return f'made and locked, but not opened again: {e}'
    finally:
        # Only the keyring that this step made.
        if new and new != '/' and str(prop(new, 'org.freedesktop.Secret.Collection', 'Label')) == 'sui test': I(new, 'org.freedesktop.Secret.Collection').Delete()

def login():
    d = [p for p in pids('sui') if 'daemon' in open(f'/proc/{p}/cmdline').read()]
    h = pids('Hyprland')
    if not d or not h: raise Later('sui or Hyprland is not running')
    late = max(map(age, h)) - age(d[0])
    if late > 60: raise Later('sui was started by hand since you logged in. Log out and in, then run this again.')
    return f'sui came {max(late, 0)} s after the desktop; night light: {"on duty" if pids("hyprsunset") else "not running"}'

def share():
    p = run('pgrep', '-u', str(os.getuid()), '-f', '^/usr/lib/xdg-desktop-portal-hyprland')[1].split()
    if not p: raise Later('the sharing service does not run')
    if not os.path.exists(CONF): raise Later(f'{CONF} is missing, see "Sharing the screen" in the README')
    if time.time() - age(p[0]) < os.path.getmtime(CONF): raise Later('the sharing service is older than its settings. Log out and in, then run this again.')
    r = run(sys.executable, os.path.abspath(__file__), '--cast', t=90)
    return r[1] or f'no answer: {r[0]} {r[2][-120:]}'

def cast():
    """What a browser does when it wants to share the screen. Runs on its own, so that its end also ends the sharing."""
    import dbus
    b, n = dbus.SessionBus(), str(os.getpid()); D = lambda **k: dbus.Dictionary(k, signature='sv')
    i = dbus.Interface(b.get_object('org.freedesktop.impl.portal.desktop.hyprland', '/org/freedesktop/portal/desktop'), 'org.freedesktop.impl.portal.ScreenCast')
    h, s = (dbus.ObjectPath(f'/org/freedesktop/portal/desktop/{k}/sui/t{n}') for k in ('request', 'session'))
    i.CreateSession(h, s, 'sui-try', D())
    if i.SelectSources(h, s, 'sui-try', D(types=dbus.UInt32(3), multiple=False), timeout=80)[0]: return print('nothing was shared')
    r = i.Start(h, s, 'sui-try', '', D(), timeout=15)
    size = [' × '.join(str(int(x)) for x in t[1]['size']) for t in r[1].get('streams', []) if 'size' in t[1]]
    dbus.Interface(b.get_object('org.freedesktop.impl.portal.desktop.hyprland', s), 'org.freedesktop.impl.portal.Session').Close()
    print(f'shared a picture of {size[0]}, and stopped' if size else 'the choice arrived, but no picture')

def sleep():
    if input('     This suspends the whole computer, also everything that runs on it. Type yes to do it: ').strip() != 'yes': raise Later('not suspended')
    was = pids('sui'); t = time.time()
    r = run('systemctl', 'suspend')
    if r[0]: return f'could not suspend: {r[2]}'
    input('     Wake it up, unlock it, look at both screens. Then press Enter here. ')
    return f'away for {int(time.time() - t)} s; sui {"went on running" if pids("sui") == was else "was started again"}'

def box():
    call('dot.toggle'); return None
def chinese():
    if not pids('fcitx5'): raise Later('fcitx5 does not run')
    return box()

def snap():
    call('screen.capture')
    until(lambda: any(n.get('app') == 'Screenshot' for n in get('notifications.list') or []), 30)
    kind = run('wl-paste', '-l')[1]
    return 'a picture is on the clipboard' if 'image/png' in kind else 'no picture on the clipboard'

def volume():
    a = get('audio.level'); call('dot.open', what='volume'); input('     Press Enter here when you are done with the ring. ')
    return f'volume was {a}, is {get("audio.level")}'

def radio():
    n = get('network') or {}
    if n.get('wifi') is None and not (get('bluetooth') or {}): raise Later('no Wi-Fi and no Bluetooth here')
    call('dot.open', what='wifi' if n.get('wifi') else 'bluetooth'); return None

def theme():
    c = get('config') or {}; was = (c.get('face'), c.get('avatar_theme') is True)
    call('dot.set_face', name='soft_cat'); call('theme.set_avatar', on=True)
    keep = False
    try:
        input('     Look around: an empty workspace, the colours, the edges of the windows. Then press Enter here. ')
        keep = input('     Keep it on? Type yes, or press Enter to get your own look back: ').strip().lower() == 'yes'
    finally:
        if not keep: call('theme.set_avatar', on=was[1]); call('dot.set_face', name=was[0])
    return 'kept' if keep else 'put back'

def clock():
    m = next((m for m in (get('desktop.monitors') or []) if m['focused']), None)
    free = [w['id'] for w in m['list'] if not w['app']] if m else []
    if not free: raise Later('no empty workspace on this screen')
    input('     This goes to an empty workspace for 10 seconds and comes back. Press Enter to go. ')
    call('workspace.go', number=free[-1])
    try: time.sleep(10)
    finally: call('workspace.go', number=m['active'])
    return None

def memory():
    l = pids('sui'); kb, tick = 0, lambda: sum(int(x) for p in l for x in open(f'/proc/{p}/stat').read().rsplit(')', 1)[1].split()[11:13])
    for p in l: kb += sum(int(x) for x in re.findall(r'Vm(?:RSS|Swap):\s+(\d+)', open(f'/proc/{p}/status').read()))
    if not l: raise Later('sui is not running')
    a = tick(); print('     Measuring for 10 seconds. Keep your hands off.'); time.sleep(10)
    return f'{kb / 1024:.0f} MB with swap after {max(map(age, l)) / 3600:.1f} h, processor {(tick() - a) / os.sysconf("SC_CLK_TCK") * 10:.1f} % of one core'


def lock():
    # Asked once before anything locks: if the check itself did not work, nobody could get back in.
    p = subprocess.Popen(['systemd-ask-password', '-n', '--echo=masked', 'Your login password, once, to see that sui can check it:'], stdout=subprocess.PIPE)
    r = subprocess.run([SUI, 'check-password'], stdin=p.stdout, capture_output=True, text=True)
    p.stdout.close(); p.wait()
    if r.returncode: return f'the check said no ({r.stdout.strip() or "wrong or empty password"}), so nothing was locked. Do not try more than twice'
    print('   The check works. Locking now.')
    call('system.lock')
    t = time.time()
    if not until(lambda: get('lock') in (None, 'null', ''), 600): return 'still locked after ten minutes'
    return f'locked and opened again after {time.time() - t:.0f} s'
STEPS = [
    ('lock', 'Lock screen', 'First you type your login password here, once and correctly. If that works, the screen locks.\nLeave it alone for ten seconds to see the cat sleep, then type the password and press Enter.\nIf anything goes wrong: Ctrl+Alt+F3, log in, and run  hyprctl --instance 0 eval "hl.clear_crashed_lockscreen()"', 'Did it feel like moving to an empty workspace, and back?', lock),
    ('password', 'Admin password', 'A card with a lock comes up at the dot. Type your password ONCE, correctly.\nIf it is refused, press Escape and stop: three wrong ones lock your account.', 'Did the card look right, and did it close by itself?', password),
    ('keyring', 'Keyring', 'This makes a small keyring only for this test and removes it at the end. Yours is not touched.\nThink of any password, not a real one. You type it three times: twice to make the keyring, once to open it.', 'Was it clear what the card wanted?', keyring),
    ('screenshot', 'Screenshot', 'Draw an area with the mouse. A small preview follows.\nTry Edit or Save on it.', 'Did the preview come, and was it quick enough?', snap),
    ('talk', 'Talking to it', 'The dot opens. Type "volume 40" slowly, look at the eyes, then press Enter or Escape.', 'Does it feel like talking to it? Too much, too little?', box),
    ('volume', 'Volume ring', 'A and D choose a program, W and S change its volume. Escape closes it.', 'Right direction, right speed, easy to read?', volume),
    ('left', 'Left hand only', 'The dot opens. Hold Alt to see the keys, and reach something with only your left hand.', 'Which button was hard to reach or to understand?', box),
    ('radio', 'Bluetooth or Wi-Fi', 'The list opens. Connect a device or join a network, if there is one near you.', 'Did it connect, and did the dot tell you so?', radio),
    ('chinese', 'Chinese typing', 'The dot opens. Switch fcitx to Chinese and type a few words.', 'Did the words arrive, and where did the list of words appear?', chinese),
    ('theme', 'Theme of the soft cat', 'Your dot becomes the soft cat, with its own wallpaper, colours and window edges.', 'What would you change?', theme),
    ('clock', 'Wall clock', 'On an empty screen the dot grows into a clock.', 'Size, place, look?', clock),
    ('share', 'Sharing the screen', 'A list comes up at the dot, as when a call wants to see your screen. Choose something.\nIt is shared with nobody and stops at once.', 'Was the list clear?', share),
    ('login', 'After logging in', 'This only looks at whether sui came up by itself.', 'Was anything missing or doubled right after logging in?', login),
    ('suspend', 'Suspend and wake', 'The computer goes to sleep, and you wake it up.', 'Were the dot, the clock and the wallpaper there again on both screens?', sleep),
    ('memory', 'Memory', 'Best after a day of use. The aim is well below 80 MB.', 'Did sui ever feel slow or in the way?', memory),
]


def ask(q):
    # What was typed while the dot had the screen does not count as an answer.
    time.sleep(.2); termios.tcflush(sys.stdin, termios.TCIFLUSH)
    return input(q).strip()
def write(done):
    os.makedirs(DIR, exist_ok=True)
    for f, s in ((SAVE, json.dumps(done, ensure_ascii=False, indent=1)), (REPORT, report(done))):
        with open(f + '.new', 'w') as o: o.write(s)
        os.replace(f + '.new', f)
def report(done):
    l = ['# Feedback on sui', '']
    for id, name, *_ in STEPS:
        d = done.get(id)
        l += [f'## {name}: {d["answer"] if d else "not tried"}'] + ([f'{d["when"]}, version {d["version"]}'] + [f'- Seen by the script: {d["seen"]}'] * bool(d['seen']) + [f'- Comment: {d["comment"]}'] * bool(d['comment']) if d else []) + ['']
    return '\n'.join(l)

def main():
    a = sys.argv[1:]
    if a == ['--cast']: return cast()
    if a in (['-h'], ['--help']): return print(__doc__)
    try: done = json.load(open(SAVE))
    except (OSError, ValueError): done = {}
    if a == ['--list']:
        for id, name, *_ in STEPS: print(f'{id:<11} {name:<24} {done.get(id, {}).get("answer", "-")}')
        return
    wrong = [x for x in a if x not in [s[0] for s in STEPS]]
    if wrong: sys.exit(f'No step called {", ".join(wrong)}. See: --list')
    if not sys.stdin.isatty(): sys.exit('Run this in a terminal, it asks you things.')
    if not run(SUI, 'get', 'audio')[1]: sys.exit('sui is not running.')
    version = run('git', '-C', HERE, 'describe', '--always', '--dirty', '--exclude=*')[1] or run(SUI, '--version')[1]
    todo = [s for s in STEPS if (s[0] in a if a else done.get(s[0], {}).get('answer') != 'works')]
    if not todo: return print(f'Everything is answered. Your answers: {REPORT}')
    print(f'{len(todo)} steps. Before each one you can press Enter to start it, s to leave it for later, or q to stop.')
    for n, (id, name, what, question, f) in enumerate(todo, 1):
        print(f'\n\033[1m{n}/{len(todo)}  {name}\033[0m\n' + '\n'.join('     ' + x for x in what.split('\n')))
        k = ask('     Enter, s or q: ').lower()
        if k == 'q': break
        if k == 's': continue
        while True:
            try: seen = f()
            except Later as e: seen, k = str(e), '3'; print(f'     Not now: {e}')
            # One broken step must not end the others.
            except Exception as e: seen, k = f'the test itself failed: {e!r}', ''
            else:
                k = ''
                if seen: print(f'     Seen: {seen}')
            if k != '3':
                if seen and seen.startswith('the test'): print(f'     {seen}')
                print(f'     {question}')
                while k not in ('1', '2', '3', '4'): k = ask('     1 works, 2 problem, 3 later, 4 again: ')
            if k != '4': break
        note = ask('     Comment (or just Enter): ')
        done[id] = {'answer': WORDS[k], 'seen': seen or '', 'comment': note, 'when': time.strftime('%Y-%m-%d %H:%M'), 'version': version}
        write(done)
    write(done); print(f'\nThank you. Your answers are in {REPORT}\nTell your agent: read my feedback.')

if __name__ == '__main__':
    try: main()
    except (KeyboardInterrupt, EOFError): print('\nStopped. What you answered is kept.')
