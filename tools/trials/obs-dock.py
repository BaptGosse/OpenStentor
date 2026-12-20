"""Tries the dock inside a real OBS, with the application in demo mode. For a throwaway machine: `.github/workflows/obs-trial.yml`.
Usage: obs-dock.py APPLICATION xcb   (RUNNER_TEMP: a folder for the trial)"""
import json, os, pathlib, signal, socket, subprocess, sys, time
S = pathlib.Path(__file__).resolve().parent; T = pathlib.Path(os.environ['RUNNER_TEMP']) / 'trial'; (T / 'tmp/shots/dock').mkdir(parents=True, exist_ok=True)
APP = sys.argv[1]; print('OBS on', sys.argv[2]); DOCK, WSP, CDP = 19176, 14455, 19222; PASSWORD = 'essai-local-1234'; SCENES = ['Intro', 'Caméra', 'Écran', 'Pause']
place = T / 'demo-obs'; place.mkdir(exist_ok=True); HOME = T / 'demo-home/demo-obs'; conf = HOME / 'config/openstentor/demo'; conf.mkdir(parents=True, exist_ok=True)
(conf / 'preferences.json').write_text(json.dumps({'obs_dock_enabled': True, 'obs_dock_port': DOCK, 'obs_control': True, 'obs_address': f'127.0.0.1:{WSP}'}))
pw = conf / 'obs-password'; pw.write_text(PASSWORD); pw.chmod(0o600)
failed = []
def ok(c, what, more=''):
    if not c: failed.append(what)
    print(('OK  ' if c else 'NO  ') + what + ('' if c else f' {more}'), flush=True); return c
def ask(method, **params):
    with socket.socket(socket.AF_UNIX) as s:
        s.settimeout(10); s.connect(str(HOME / 'o.sock')); s.sendall((json.dumps({'jsonrpc': '2.0', 'id': 7, 'method': method, 'params': params}) + '\n').encode())
        for line in s.makefile():
            m = json.loads(line)
            if m.get('id') == 7: return m.get('result', {'ERROR': m.get('error')})
def until(what, test, limit):
    t = time.monotonic(); last = None
    while time.monotonic() - t < limit:
        try:
            last = test()
            if last: return ok(True, f'{what} ({time.monotonic() - t:.1f} s)')
        except (OSError, KeyError, TypeError): pass
        time.sleep(0.2)
    return ok(False, what, last)
O = HOME / 'obs'; cfg = O / 'config/obs-studio'
def obs_files(key):
    for d in ('basic/profiles/Essai', 'basic/scenes', 'plugin_config/obs-websocket'): (cfg / d).mkdir(parents=True, exist_ok=True)
    docks = json.dumps([{'title': 'OpenStentor', 'url': f'http://127.0.0.1:{DOCK}/dock?key={key}', 'uuid': '0123456789abcdef0123456789abcdef'}])
    version = (32 << 24) | (1 << 16) | 1
    (cfg / 'global.ini').write_text(f'[General]\nLastVersion={version}\nPre31Migrated=true\nInfoIncrement=9999\nBrowserHWAccel=false\nMaxLogs=3\n')
    (cfg / 'user.ini').write_text(f'[General]\nFirstRun=true\nConfirmOnExit=false\nBrowserHWAccel=false\nEnableAutoUpdates=false\nLastVersion={version}\n[Basic]\nProfile=Essai\nProfileDir=Essai\nSceneCollection=Essai\nSceneCollectionFile=Essai\nConfigOnNewProfile=false\n[BasicWindow]\nExtraBrowserDocks={docks}\n')
    (cfg / 'basic/profiles/Essai/basic.ini').write_text('[General]\nName=Essai\n[Video]\nBaseCX=1280\nBaseCY=720\nOutputCX=1280\nOutputCY=720\nFPSCommon=10\n')
    (cfg / 'basic/scenes/Essai.json').write_text(json.dumps({'name': 'Essai', 'current_scene': 'Intro', 'current_program_scene': 'Intro', 'scene_order': [{'name': n} for n in SCENES], 'sources': [{'id': 'scene', 'versioned_id': 'scene', 'name': n, 'settings': {'id_counter': 0, 'custom_size': False, 'items': []}} for n in SCENES], 'groups': [], 'transitions': [], 'current_transition': 'Fade', 'transition_duration': 300}))
    (cfg / 'plugin_config/obs-websocket/config.json').write_text(json.dumps({'first_load': False, 'server_enabled': True, 'server_port': WSP, 'alerts_enabled': False, 'auth_required': True, 'server_password': PASSWORD}))
def start_obs():
    for d in ('cache', 'data', 'state', 'home'): (O / d).mkdir(parents=True, exist_ok=True)
    env = {k: v for k, v in os.environ.items() if k != 'WAYLAND_DISPLAY'}
    env |= {'HOME': str(O / 'home'), 'XDG_CONFIG_HOME': str(O / 'config'), 'XDG_CACHE_HOME': str(O / 'cache'), 'XDG_DATA_HOME': str(O / 'data'), 'XDG_STATE_HOME': str(O / 'state'), 'PULSE_SERVER': 'unix:/nonexistent', 'PIPEWIRE_REMOTE': 'nonexistent', 'JACK_NO_START_SERVER': '1', 'QT_QPA_PLATFORM': sys.argv[2]}
    return subprocess.Popen(['obs', '--multi', '--disable-updater', '--disable-missing-files-check', f'--remote-debugging-port={CDP}', '--remote-allow-origins=*', '--no-sandbox', '--disable-gpu-sandbox', '--in-process-gpu', '--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader'], cwd=place, env=env, start_new_session=True, stdout=open(place / 'obs.txt', 'ab'), stderr=subprocess.STDOUT)
def stop(p):
    try: os.killpg(p.pid, signal.SIGTERM); p.wait(12)
    except subprocess.TimeoutExpired: os.killpg(p.pid, signal.SIGKILL); p.wait(5)
    except ProcessLookupError: pass
(place / 'obs.txt').write_text(''); app = subprocess.Popen([APP, '--demo', '--page', 'obs'], cwd=place, env=os.environ | {'XDG_CACHE_HOME': str(HOME / 'cache'), 'XDG_DATA_HOME': str(HOME / 'data'), 'XDG_CONFIG_HOME': str(HOME / 'config'), 'XDG_STATE_HOME': str(HOME / 'state'), 'OPENSTENTOR_SHOWS_DIR': str(HOME / 'data/shows'), 'OPENSTENTOR_SOCKET': str(HOME / 'o.sock')}, start_new_session=True, stdout=open(place / 'app.txt', 'wb'), stderr=subprocess.STDOUT); obs = None
try:
    until('the application answers', lambda: ask('state.get'), 30); key = next(HOME.rglob('config/**/obs-dock-key')).read_text().strip()
    ok(ask('obs.state')['state'] != 'connected', 'OBS closed: the application says it is not connected', ask('obs.state')); obs_files(key); obs = start_obs()
    if until('a real OBS is connected, with its password', lambda: ask('obs.state')['state'] == 'connected', 60):
        st = ask('obs.state'); ok(st['scenes'] == SCENES and st['program'] == 'Intro', 'its scenes are listed in its order', st)
        js = subprocess.run(['node', str(S / 'obs-dock.mjs'), f'http://127.0.0.1:{CDP}', str(T / 'tmp/shots/dock'), str(HOME / 'o.sock')], capture_output=True, text=True, timeout=90); print(js.stdout.strip(), js.stderr.strip()[-900:], flush=True); ok(js.returncode == 0 and 'NO  ' not in js.stdout, 'every check inside OBS')
        ask('obs.studio', on=False); time.sleep(0.5); r = ask('obs.transition'); ok('ERROR' in r and r['ERROR']['data']['code'] == 'wrong_state', 'take without studio mode is refused in words', r)
        stop(obs); until('OBS closed: the application notices', lambda: ask('obs.state')['state'] != 'connected', 10); obs = start_obs(); until('OBS opened again: connected again without a touch', lambda: ask('obs.state')['state'] == 'connected', 60)
        pw.write_text('wrong'); ok(PASSWORD not in (place / 'app.txt').read_text(errors='replace') and key not in (place / 'app.txt').read_text(errors='replace'), 'no password and no key in what the application prints')
    else: print((place / 'obs.txt').read_text(errors='replace')[-1800:])
finally:
    if obs: stop(obs)
    stop(app)
sys.exit(1 if failed else 0)
