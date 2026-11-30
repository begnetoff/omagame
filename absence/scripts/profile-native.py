#!/usr/bin/env python3
"""Sample a native game without touching player saves. Opens a window for 8 seconds."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

binary = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else Path(__file__).resolve().parent.parent / 'target/release/absence'
with tempfile.TemporaryDirectory(prefix='absence-profile-') as scratch:
    process = subprocess.Popen([str(binary), sys.argv[2] if len(sys.argv) > 2 else '--play'], env=dict(os.environ, XDG_DATA_HOME=scratch, XDG_CONFIG_HOME=scratch))
    try:
        time.sleep(3)
        def cpu_ticks():
            fields = Path(f'/proc/{process.pid}/stat').read_text().split()
            return int(fields[13]) + int(fields[14])
        first = cpu_ticks()
        begin = time.monotonic()
        time.sleep(5)
        cpu = 100 * (cpu_ticks()-first) / os.sysconf('SC_CLK_TCK') / (time.monotonic()-begin)
        status = Path(f'/proc/{process.pid}/status').read_text().splitlines()
        values = {key: int(next(row.split()[1] for row in status if row.startswith(key+':'))) for key in ('VmRSS','VmHWM')}
        print(json.dumps({'rss_kib':values['VmRSS'],'peak_kib':values['VmHWM'],'idle_cpu_one_core_percent':round(cpu,2)}, indent=2))
    finally:
        process.terminate()
        process.wait(timeout=5)
