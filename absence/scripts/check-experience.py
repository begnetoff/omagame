#!/usr/bin/env python3
"""Click through settings and a complete tutorial in a disposable compositor.

Uses the same scoped environment and test pointer as check-display.py. No player
saves, compositor configuration or preferences are changed. See docs/EXPERIENCE.md.
"""
import json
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
output = project / 'artifacts/visual-update/interactive'
output.mkdir(parents=True, exist_ok=True)
pointer = project / 'artifacts/hidpi/click'
assert pointer.is_file(), 'Build the test-only virtual pointer as described in HIDPI.md'


def ctl(*args):
    return subprocess.check_output(['hyprctl', *args], env=env, text=True)


assert any(m['name'] == 'ABSENCE-TEST' for m in json.loads(ctl('-j', 'monitors')))


def state():
    return json.loads((live / 'metrics.json').read_text())


def wait(condition, description, timeout=12):
    begin = time.monotonic()
    last = {}
    while time.monotonic() - begin < timeout:
        if process.poll() is not None:
            raise RuntimeError(f'Game exited: {process.returncode}')
        try:
            last = state()
            if condition(last):
                return last
        except (FileNotFoundError, json.JSONDecodeError):
            pass
        time.sleep(0.08)
    (output / 'failure.json').write_text(json.dumps(last, indent=2))
    raise RuntimeError(f'Timed out: {description}')


def key(*args):
    subprocess.run(['wtype', *args], env=env, check=True)
    time.sleep(0.15)


def click(x, y):
    s = state()
    c = next(c for c in json.loads(ctl('-j', 'clients')) if c['pid'] == process.pid)
    point = [round(c['at'][i] + (s['origin'][i] + [x,y][i] * s['pixels_per_unit']) / s['dpi']) for i in range(2)]
    ctl('dispatch', 'movecursor', f'{point[0]} {point[1]}')
    subprocess.run([str(pointer)], env=env, check=True)
    time.sleep(0.25)


def button(label):
    s = wait(lambda s: any(c['label'].startswith(label) for c in s['controls']), f'button {label}')
    c = next(c for c in s['controls'] if c['label'].startswith(label))
    x,y,w,h = c['rect']
    click(x+w/2, y+h/2)


def screenshot(name):
    subprocess.run(['grim','-o','ABSENCE-TEST',str(output/f'{name}.png')],env=env,check=True)
    (output/f'{name}.json').write_text(json.dumps(state(),indent=2))
    print(name, flush=True)


def tile(x,y):
    s = state()
    click(248+900/2+(x+0.5-s['camera'][0])*s['map_zoom'],114+628/2+(y+0.5-s['camera'][1])*s['map_zoom'])


def next_step(step):
    wait(lambda s: s['tutorial_step'] == step and s['tutorial_ready'],f'lesson {step} ready',20)
    button('NEXT >')
    wait(lambda s: s['tutorial_step'] == step+1,f'lesson {step+1}')


with tempfile.TemporaryDirectory(prefix='absence-experience-') as scratch:
    env.update(XDG_DATA_HOME=scratch,XDG_CONFIG_HOME=scratch)
    live = Path(scratch)/'probe'
    ctl('dispatch','focusmonitor','ABSENCE-TEST')
    with (output/'game.log').open('w') as log:
        process = subprocess.Popen([str(project/'target/release/absence'),'--display-check',str(live)],env=env,stdout=log,stderr=log,start_new_session=True)
        try:
            wait(lambda s: s['framebuffer']==[1920,1200], 'native framebuffer')
            ctl('dispatch','focuswindow','pid:'+str(process.pid))
            if not state()['paused']:
                key('-k','space')
                wait(lambda s: s['paused'],'paused campaign')
            key('-k','Escape')
            button('SETTINGS / LANGUAGE')
            button('Русский')
            wait(lambda s: s['language']=='russian','Russian selected')
            for label, theme in [('PAPER UNIVERSE','blueprint'),('CLASSIC SIGNAL','classic'),('SIGNAL FOUNDRY','foundry')]:
                button(label)
                wait(lambda s: s['theme']==theme,theme)
                screenshot('settings-'+theme+'-ru')
            key('-k','Escape')
            held = state()['game_digest']
            key('-k','Escape')
            button('LEARN TO PLAY')
            wait(lambda s: s['tutorial_step']==0,'practice entered')
            assert state()['held_digest']==held
            screenshot('practice-intro-ru')
            next_step(0)
            # A task cannot be skipped by clicking its incomplete button.
            button('TASK IN PROGRESS')
            assert state()['tutorial_step']==1
            key('-k','1'); tile(26,29); next_step(1)
            for hotkey, x in [('2',27),('3',28),('5',29)]:
                key('-k',hotkey); tile(x,29)
            next_step(2)
            key('-k','4'); tile(26,30)
            key('-k','Escape'); tile(26,30)
            button('LOAD CARBON')
            screenshot('practice-powered-ru')
            next_step(3)
            key('-k','Tab')
            wait(lambda s: s['observed']==1,'observe other world')
            next_step(4)
            key('-P','Control_L','-M','ctrl','-k','1','-s','150','-m','ctrl','-p','Control_L')
            wait(lambda s: s['observed']==0,'return to Origin')
            tile(29,29)
            button('COLLECT UP TO 10')
            next_step(5)
            key('-k','t')
            button('DISCOVER')
            key('-k','Escape')
            next_step(6)
            screenshot('practice-complete-ru')
            button('RETURN')
            s=wait(lambda s: s['tutorial_step'] is None,'leave practice')
            assert s['game_digest']==held, 'Practice changed campaign state'
            assert s['language']=='russian' and s['theme']=='foundry'
            # Restart really resets the lesson, including all private evidence.
            key('-k','Escape'); button('LEARN TO PLAY'); next_step(0)
            button('RESTART')
            wait(lambda s:s['tutorial_step']==0,'practice restarted')
            button('LEAVE TUTORIAL')
            s=wait(lambda s:s['tutorial_step'] is None,'return after restart')
            assert s['game_digest']==held
            settings=json.loads((Path(scratch)/'absence/settings.json').read_text())
            assert settings['language']=='russian' and settings['theme']=='foundry'
            screenshot('campaign-restored-ru')
        finally:
            process.terminate();process.wait(timeout=5)
        # Restart the real application and read the same persisted settings.
        process=subprocess.Popen([str(project/'target/release/absence'),'--display-check',str(live)],env=env,stdout=log,stderr=log,start_new_session=True)
        try:
            time.sleep(2)
            s=wait(lambda s:s['language']=='russian' and s['theme']=='foundry','settings survived restart')
            assert not list(Path(scratch).rglob('universe-*.json')), 'Temporary modes wrote campaign saves'
            print('Native clicks, all lessons, restart, exact campaign restoration and preferences: PASS',flush=True)
        finally:
            process.terminate();process.wait(timeout=5)

        # The title has its own modal/input path: exercise it with native clicks.
        process=subprocess.Popen([str(project/'target/release/absence')],env=env,stdout=log,stderr=log,start_new_session=True)
        try:
            time.sleep(2)
            ctl('dispatch','focuswindow','pid:'+str(process.pid))
            click(500,613)  # Title Settings, below the seed field.
            click(600,550)  # A covered seed button must not receive this click.
            click(650,241)  # English, using the actual settings row.
            for _ in range(50):
                if json.loads((Path(scratch)/'absence/settings.json').read_text())['language']=='english': break
                time.sleep(0.1)
            else: raise RuntimeError('Title language control did not work')
            key('-k','Escape')
            click(220,613)  # Learn to Play from the title.
            time.sleep(0.3)
            key('-k','F5')
            assert not list(Path(scratch).rglob('universe-*.json'))
            click(1060,586)  # Leave Tutorial returns to the title.
            time.sleep(0.5)
            subprocess.run(['grim','-o','ABSENCE-TEST',str(output/'title-restored-en.png')],env=env,check=True)
            key('-k','Escape')
            process.wait(timeout=5)
            assert process.returncode==0
            assert not list(Path(scratch).rglob('universe-*.json'))
            print('Title Settings, modal input blocking, tutorial return and clean quit: PASS',flush=True)
        finally:
            if process.poll() is None:
                process.terminate();process.wait(timeout=5)
