#!/usr/bin/env python3
"""Exercise a separately launched disposable Hyprland instance, never the desktop.

The environment JSON must identify a /tmp/abs-dpi-* runtime and an ABSENCE-TEST
headless output. See docs/HIDPI.md for setup and evidence. Uses only stdlib,
hyprctl, wtype and grim. Game saves/settings are isolated and child is reaped.
"""
import json
import math
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

project = Path(__file__).resolve().parent.parent
context = json.loads(Path(sys.argv[1]).read_text())
assert context['XDG_RUNTIME_DIR'].startswith('/tmp/abs-dpi-'), 'Refusing the user desktop'
env = dict(os.environ, **context)
output = project / 'artifacts/hidpi/matrix'
output.mkdir(parents=True, exist_ok=True)


def ctl(*args):
    return subprocess.check_output(['hyprctl', *args], env=env, text=True)


def monitor():
    return next(m for m in json.loads(ctl('-j', 'monitors')) if m['name'] == 'ABSENCE-TEST')


assert monitor()['name'] == 'ABSENCE-TEST'


def wait_for(condition, description, timeout=10):
    start = time.monotonic()
    while time.monotonic() - start < timeout:
        if process.poll() is not None:
            raise RuntimeError(f'Game exited: {process.returncode}')
        try:
            state = json.loads((live / 'metrics.json').read_text())
            if condition(state):
                return state
        except (FileNotFoundError, json.JSONDecodeError):
            pass
        time.sleep(0.1)
    (output/'failure.json').write_text(json.dumps(dict(state,clients=json.loads(ctl('-j','clients')),monitors=json.loads(ctl('-j','monitors'))),indent=2))
    raise RuntimeError(f'Timed out: {description}; last geometry {state}')


def client():
    return next(c for c in json.loads(ctl('-j', 'clients')) if c['pid'] == process.pid)


def key(*args):
    tool_env={k:v for k,v in env.items() if k!='WAYLAND_DEBUG'}
    subprocess.run(['wtype', *args], env=tool_env, check=True)


def chord(name):
    key('-P','Control_L','-M','ctrl','-k',name,'-s','150','-m','ctrl','-p','Control_L')


def snapshot(name, state):
    current = client()
    expected = [math.floor(n * state['dpi'] + 0.5) for n in current['size']]
    assert state['framebuffer'] == expected, (name, state, current)
    assert state['logical'] == current['size'], (name,state,current)
    subprocess.run(['grim', '-o', 'ABSENCE-TEST', str(output / f'{name}.png')], env={k:v for k,v in env.items() if k!='WAYLAND_DEBUG'}, check=True)
    (output / f'{name}.json').write_text(json.dumps(dict(state, client=current), indent=2))
    print(name, 'logical', current['size'], 'framebuffer', expected, 'DPI', state['dpi'], flush=True)


with tempfile.TemporaryDirectory(prefix='abs-dpi-game-') as scratch:
    env.update(XDG_DATA_HOME=scratch, XDG_CONFIG_HOME=scratch, WAYLAND_DEBUG='client')
    ctl('dispatch','focusmonitor','ABSENCE-TEST')
    live = Path(scratch) / 'probe'
    with (output / 'wayland.log').open('w') as log:
        process = subprocess.Popen([str(project / 'target/release/absence'), '--display-check', str(live), '--windowed'],
                                   env=env, stdout=log, stderr=log, start_new_session=True)
        try:
            wait_for(lambda s: s['framebuffer'][0] > 1, 'initial surface')
            current = client()
            ctl('dispatch', 'focuswindow', 'address:' + current['address'])
            if not current['floating']:
                ctl('dispatch', 'togglefloating', 'address:' + current['address'])
            ctl('dispatch', 'resizewindowpixel', 'exact 1001 701,address:' + current['address'])
            chord('1')
            wait_for(lambda s: s['observed'] == 0, 'keyboard observation shortcut')
            for scale in [1.0, 1.25, 1.5, 2.0]:
                ctl('keyword', 'monitor', f'ABSENCE-TEST,1920x1200@60,1920x0,{scale}')
                ctl('dispatch','resizewindowpixel','exact 1001 701,address:'+client()['address'])
                state = wait_for(lambda s: s['dpi'] == scale and not s['fullscreen'] and s['framebuffer'] == [math.floor(1001*scale+0.5), math.floor(701*scale+0.5)], f'windowed scale {scale}')
                snapshot(f'{int(scale*100)}-windowed', state)
                key('-k', 'F11')
                state = wait_for(lambda s: s['dpi'] == scale and s['fullscreen'] and s['framebuffer'] == [1920, 1200], f'fullscreen scale {scale}')
                # Move the actual compositor pointer to a known map hitbox.
                surface = client()
                pixel = [state['origin'][i] + [700, 400][i]*state['pixels_per_unit'] for i in range(2)]
                point = [round(surface['at'][i]+pixel[i]/scale) for i in range(2)]
                ctl('dispatch', 'movecursor', f'{point[0]} {point[1]}')
                state = wait_for(lambda s: s['map_hit'] and abs(s['mouse_ui'][0]-700)<3 and abs(s['mouse_ui'][1]-400)<3, 'native pointer-to-hitbox alignment')
                snapshot(f'{int(scale*100)}-fullscreen', state)
                key('-k', 'F11')
                wait_for(lambda s: not s['fullscreen'] and s['framebuffer'] == [math.floor(1001*scale+0.5), math.floor(701*scale+0.5)], 'restore exact window dimensions')
            key('-k', 'F11')
            state=wait_for(lambda s: s['fullscreen'] and s['framebuffer'] == [1920,1200], 'UI scale check')
            # An optional test-only virtual pointer validates real click routing.
            pointer=project/'artifacts/hidpi/click'
            if pointer.exists():
                surface=client()
                pixel=[state['origin'][i]+[614,344][i]*state['pixels_per_unit'] for i in range(2)]
                point=[round(surface['at'][i]+pixel[i]/state['dpi']) for i in range(2)]
                ctl('dispatch','movecursor',f'{point[0]} {point[1]}')
                subprocess.run([str(pointer)],env={k:v for k,v in env.items() if k!='WAYLAND_DEBUG'},check=True)
                wait_for(lambda s:s['selected']==29*64+28,'actual Furnace click at 200% display scaling')
                print('Actual map hitbox click selected the intended Furnace.',flush=True)
            chord('minus')
            for ui in [75,100,125,150,175,200]:
                state=wait_for(lambda s: s['ui_scale']==ui and s['framebuffer']==[1920,1200],f'UI scale {ui}')
                snapshot(f'ui-{ui}',state)
                if ui<200: chord('equal')
            if pointer.exists():
                for fraction in [0,1]:
                    for axis in [0,1]:
                        surface=client();state=json.loads((live/'metrics.json').read_text());fw,fh=state['framebuffer']
                        pixel=[26 if fraction==0 else fw-26,fh-14] if axis==0 else [fw-14,26 if fraction==0 else fh-26]
                        point=[round(surface['at'][i]+pixel[i]/state['dpi']) for i in range(2)]
                        ctl('dispatch','movecursor',f'{point[0]} {point[1]}')
                        subprocess.run([str(pointer)],env={k:v for k,v in env.items() if k!='WAYLAND_DEBUG'},check=True)
                        target=-state['overflow'][axis]*fraction
                        wait_for(lambda s:abs(s['origin'][axis]-target)<1.0,'UI scrollbar click')
                    snapshot(f'ui-200-pan-{fraction}',json.loads((live/'metrics.json').read_text()))
                chord('0')
                wait_for(lambda s:s['ui_scale']==100 and s['overflow']==[0,0],'reset fit shortcut')
                print('Actual scrollbar clicks reached all enlarged UI edges; Ctrl+0 restored fit.',flush=True)
            print('Passed: live DPI changes, eight mode/scale cases, fullscreen restores, native pointer mapping and six independent UI scales.', flush=True)
        finally:
            process.terminate()
            process.wait(timeout=5)
