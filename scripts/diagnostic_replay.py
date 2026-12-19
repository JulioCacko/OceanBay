"""Pair a separate screenshot replay with a measured downtown run."""

import argparse
import hashlib
import html
import json
import math
from pathlib import Path
import shutil

from benchmark_pressure import seconds
from diagnostic_report import export, read_run
from verify_short_run import verify


MARKS = ('quarter', 'half', 'three_quarters')
MAX_LATE_MS = 250
MAX_POSITION_M = 2


def read(folder, name):
    return json.loads((folder / name).read_text(encoding='utf-8-sig'))


def checkpoints(folder):
    events = [json.loads(line) for line in (folder / 'scenario.jsonl').read_text(encoding='utf-8-sig').splitlines() if line]
    starts = [e for e in events if (e['event'], e['name']) == ('phase', 'flight')]
    marks = [e for e in events if e['event'] == 'checkpoint' and e['name'] in MARKS]
    if len(starts) != 1 or tuple(e['name'] for e in marks) != MARKS:
        raise ValueError('Expected one flight with three ordered checkpoints')
    start = seconds(starts[0])
    for event, target in zip(marks, (15, 30, 45)):
        event['elapsed_s'] = seconds(event) - start
        if abs(event['elapsed_s'] - target) > 0.5:
            raise ValueError('Checkpoint outside the short downtown schedule')
    return {e['name']: e for e in marks}


def distance(a, b):
    if not all(isinstance(p, list) and len(p) == 3 and all(math.isfinite(n) for n in p) for p in (a, b)):
        raise ValueError('Missing or invalid checkpoint coordinates')
    return math.dist(a, b)


def match_runs(measurement, replay):
    if measurement.resolve() == replay.resolve():
        raise ValueError('Use separate measurement and screenshot folders')
    first = read(measurement, 'conditions.json')
    second = read(replay, 'conditions.json')
    if (first.get('purpose') != 'measurement' or second.get('purpose') != 'screenshots'
            or Path(second['replay_of']).resolve() != measurement.resolve()):
        raise ValueError('The replay does not reference this measurement')
    for key in ('engine_sha256', 'profile', 'gpu', 'reserve', 'standby', 'detail', 'source_sha256',
                'cache_selected_files_sha256', 'render_evidence', 'native_title_sizes'):
        if not first.get(key) or first[key] != second.get(key):
            raise ValueError(f'Replay differs from measurement in {key}')
    for name in ('graphics.json', 'bench-plan.json'):
        if read(measurement, name) != read(replay, name):
            raise ValueError(f'Replay differs from measurement in {name}')
    for folder, is_replay in ((measurement, False), (replay, True)):
        check = verify(folder, replay=is_replay)
        if check['issues']:
            raise ValueError(f'{folder.name}: {", ".join(check["issues"])}')
    return checkpoints(measurement), checkpoints(replay)


def collect(replay, measured, captured):
    from PIL import Image

    manifest = read(replay, 'shots/shots.json')
    if (manifest.get('format') != 'ocean-bay-bench-shots' or manifest.get('version') != 1
            or manifest.get('performance_panel') is not True):
        raise ValueError('No post-overlay screenshot manifest')
    shots = manifest['shots']
    if tuple(s['checkpoint'] for s in shots) != MARKS:
        raise ValueError('Expected one screenshot per checkpoint')
    receipts = []
    for index, shot in enumerate(shots, 1):
        mark = shot['checkpoint']
        baseline, event = measured[mark], captured[mark]
        if (baseline['weather_hash'], baseline['hour']) != (event['weather_hash'], event['hour']):
            raise ValueError(f'{mark}: weather or time of day differs')
        delta = distance(baseline['position'], event['position'])
        if delta > MAX_POSITION_M or distance(shot['position'], event['position']) > 0.02:
            raise ValueError(f'{mark}: checkpoint positions differ')
        if (shot['zone'], shot['pass'], shot['hour']) != (2, 1, event['hour']):
            raise ValueError(f'{mark}: wrong route, pass or hour')
        if not 0 <= shot['late_ms'] <= MAX_LATE_MS:
            raise ValueError(f'{mark}: screenshot missed its checkpoint')
        offset = (event['elapsed_s'] - baseline['elapsed_s']) * 1000 + shot['late_ms']
        if abs(offset) > MAX_LATE_MS:
            raise ValueError(f'{mark}: screenshot is too far from the measured route time')
        expected = f'zone2-{event["hour"]:02d}h-q{index}.jpg'
        if shot['file'] != expected:
            raise ValueError(f'{mark}: wrong screenshot filename')
        path = replay / 'shots' / expected
        if path.stat().st_size != shot['bytes']:
            raise ValueError(f'{mark}: screenshot size mismatch')
        with Image.open(path) as image:
            if (image.format != 'JPEG' or image.size != (3840, 2160)
                    or list(image.size) != shot['source'] or image.size != (shot['width'], shot['height'])):
                raise ValueError(f'{mark}: expected a full 4K output capture')
            image.load()
            if all(lo == hi for lo, hi in image.getextrema()):
                raise ValueError(f'{mark}: empty screenshot')
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        if any(r['sha256'] == digest for r in receipts):
            raise ValueError(f'{mark}: duplicate screenshot')
        receipts.append(dict(file=expected, sha256=digest, checkpoint=mark, hour=event['hour'],
                             weather_hash=event['weather_hash'], position_error_m=delta, route_offset_ms=offset,
                             captured_after_checkpoint_ms=shot['late_ms'], measured_elapsed_s=baseline['elapsed_s']))
    return receipts


def publish_local(measurement, replay, out):
    measured, captured = match_runs(measurement, replay)
    receipts = collect(replay, measured, captured)
    run = read_run(measurement, measurement.name, include_frames=True)
    run['replay_screenshots'] = receipts
    export([run], out)
    cards = []
    for item in receipts:
        name = item['file']
        shutil.copyfile(replay / 'shots' / name, out / name)
        label = html.escape(item['checkpoint'].replace('_', ' ').title())
        cards.append(f'<figure style="margin:0"><a href="{name}"><img style="width:100%" alt="{label}" src="{name}"></a>'
                     f'<figcaption>{label} · {item["hour"]:02d}:00 · {item["route_offset_ms"]:+.0f} ms</figcaption></figure>')
    gallery = ('<h2>Screenshot replay</h2><p>4K output. Overlay readings belong to the replay. '
               'Charts use the separate timed flight. Offsets show the difference from the measured checkpoint.</p>'
               '<div style="display:grid;gap:16px;grid-template-columns:repeat(auto-fit,minmax(min(310px,100%),1fr))">'
               + ''.join(cards) + '</div>')
    page = out / 'index.html'
    page.write_text(page.read_text(encoding='utf-8').replace('<main>', gallery + '<main>', 1), encoding='utf-8')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    for flag in ('measurement', 'replay', 'out'):
        parser.add_argument('--' + flag, type=Path, required=True)
    args = parser.parse_args()
    publish_local(args.measurement, args.replay, args.out)
