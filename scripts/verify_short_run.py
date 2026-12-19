"""Check evidence from one short downtown diagnostic capture.

Checkpoint receipts cannot rule out a short-lived change between checkpoints.
"""
import argparse
import csv
import json
from pathlib import Path

from benchmark_pressure import flights, seconds, windows
from diagnostic_report import memory_metrics, summarize


def verify(folder, *, replay=False):
    issues = []
    def read(name):
        try:
            return json.loads((folder / name).read_text(encoding='utf-8-sig'))
        except (OSError, ValueError):
            issues.append(f'{name} missing or invalid')
            return {}
    config, ending = read('conditions.json'), read('ending.json')
    graphics = read('graphics.json')
    profile = config.get('profile')
    modern = config.get('render_evidence') == 'frame-setup-v1'
    if profile not in ('native', 'dlss'):
        issues.append('Unknown profile')
    if ending.get('session_finished') is not True or ending.get('reason') != 'short-route-complete':
        issues.append('Session did not complete')
    if ending.get('source_unchanged') is not True:
        issues.append('Original save integrity is not verified')
    if 'standby' in config:
        try:
            selected = [interval for interval in flights(folder) if not interval[0]['warmup']]
            if len(selected) != 1:
                raise ValueError('Expected one timed route')
            samples = next(windows(folder / 'memory.csv', selected))
            memory = memory_metrics(samples)
            observed = memory['standby_mode']
            if not observed or observed.lower() != config['standby']:
                issues.append('Standby mode does not match the requested policy')
            elif observed != 'Off' and memory['standby_requests'] is None:
                issues.append('Standby counters are unavailable')
            if modern:
                _, begin, end = selected[0]
                times = [begin, *(seconds(row) for row in samples), end]
                if any(b - a > 2 for a, b in zip(times, times[1:])):
                    issues.append('Memory samples leave a gap over two seconds')
        except (OSError, KeyError, TypeError, ValueError, IndexError, ZeroDivisionError, csv.Error):
            issues.append('Standby evidence missing or invalid')
    if graphics.get('texture_detail') != 'full' or graphics.get('frame_generation') != 'off':
        issues.append('Requested texture detail or frame generation does not match')
    expected = 'off' if profile == 'native' else 'dlss'
    if replay and config.get('purpose') != 'screenshots':
        issues.append('Expected a dedicated screenshot replay')
    if not replay and (config.get('purpose') == 'screenshots' or (folder / 'shots/shots.json').exists()):
        issues.append('Screenshot capture cannot be included in a timing run')
    if modern:
        native = profile == 'native'
        if not replay and config.get('purpose') != 'measurement':
            issues.append('Expected a dedicated timing run')
        if config.get('standby') not in ('report', 'guard', 'off'):
            issues.append('Missing or invalid standby policy')
        if (config.get('native_title_sizes') != ('1' if native else '0')
                or graphics.get('render_scale') != (100 if native else 75)
                or graphics.get('title_settings', {}).get('scaling_mode') != '1/1'
                or graphics.get('title_settings', {}).get('resolution') != '2560x1440'):
            issues.append('Requested scene and output sizes do not match profile')
    if graphics.get('upscaler') != expected:
        issues.append('Requested upscaler does not match profile')
    for name in ('display-before.json', 'display-after.json'):
        display = read(name)
        if display.get('Width') != 3840 or display.get('Height') != 2160:
            issues.append(f'{name} does not confirm a 4K desktop')
    try:
        text = (folder / 'engine.stderr').read_text(encoding='utf-8-sig', errors='replace')
        if not replay:
            if 'benchmark shots: a picture of the output' in text or 'shown snapshots: the pictures' in text:
                issues.append('Capture was enabled during measurement')
            if modern and 'benchmark shots: none taken (OCEANBAY_BENCH_SHOTS=0)' not in text:
                issues.append('The engine did not confirm that benchmark screenshots were disabled')
        if 'small configuration profile: streamed textures at step' in text:
            issues.append('Automatic texture reduction observed')
        if not any('small configuration profile off' in line and 'on=false' in line for line in text.splitlines()):
            issues.append('Automatic texture reduction was not confirmed disabled')
    except OSError:
        issues.append('Engine log missing')
    try:
        with (folder / 'presents.csv').open(encoding='utf-8-sig', newline='') as stream:
            frames = list(csv.DictReader(stream))
        if not frames or any(row.get('generated') not in ('0', '1') for row in frames):
            issues.append('Presentation records missing or invalid')
        elif any(row['generated'] == '1' for row in frames):
            issues.append('Generated frames observed')
    except OSError:
        issues.append('Presentation records missing')
    if modern:
        try:
            route = [interval for interval in flights(folder) if not interval[0]['warmup']]
            if len(route) != 1 or route[0][0]['zone'] != 2:
                raise ValueError('Expected one downtown flight')
            _, start, end = route[0]
            timed = next(windows(folder / 'presents.csv', route))
            summary = summarize(timed)
            if (not 59 <= end - start <= 62 or seconds(timed[0]) - start > 1
                    or end - seconds(timed[-1]) > 1 or summary['sequence_integrity'] != 'no gaps observed'):
                issues.append('Incomplete presentation coverage for the 60-second flight')
            evaluated = summary['dlss_evaluations']
            if config.get('detail') == 'timing':
                if evaluated is not None:
                    issues.append('Timing baseline unexpectedly recorded dispatch counters')
            elif config.get('detail') != 'full' or evaluated is None:
                issues.append('Missing per-present upscaler counters')
            elif (profile == 'dlss') != (evaluated > 0):
                issues.append('DLSS activity does not match the requested profile')
            if summary['upscale_failures'] or summary['native_recoveries']:
                issues.append('Upscaler failed or fell back to native color during the flight')
        except (OSError, KeyError, TypeError, ValueError, IndexError, ZeroDivisionError, csv.Error):
            issues.append('Invalid per-present upscaler evidence')
    try:
        events = [json.loads(line) for line in (folder / 'pipelines.jsonl').read_text(encoding='utf-8-sig').splitlines() if line]
        wanted = {('phase', 'flight'), ('checkpoint', 'quarter'), ('checkpoint', 'half'),
                  ('checkpoint', 'three_quarters'), ('finish', 'flyover')}
        selected = [e for e in events if (e.get('event'), e.get('name')) in wanted]
        if len(selected) != len(wanted) or {(e.get('event'), e.get('name')) for e in selected} != wanted:
            issues.append('Missing rendering checkpoints')
        for event in selected:
            if event.get('console_active') != 'series-x' or event.get('game_output') != [2560, 1440] or event.get('active_upscaler') != expected:
                issues.append('Rendering checkpoint does not match profile')
                break
            expected_internal = [1920, 1080] if profile == 'dlss' else [2560, 1440]
            if event.get('internal') != expected_internal:
                issues.append('Internal render resolution not confirmed at every checkpoint')
                break
            source = 'title-frame-setup' if profile == 'native' else 'upscale-dispatch'
            if (modern or profile == 'native') and event.get('internal_source') != source:
                issues.append('Internal render dimensions lack a matching measurement source')
                break
            if event.get('render_moved') is True or event.get('generator') is not None:
                issues.append('Render size changed or a frame generator was active')
                break
        if any(e.get('queued') is None or e.get('making') is None or e['queued'] != 0 or e['making'] != 0 for e in selected):
            issues.append('Pipeline preparation was active or unreported at a checkpoint')
    except (OSError, ValueError):
        issues.append('Rendering checkpoints missing or invalid')
    return {'status': 'inconclusive' if issues else 'checkpoint-evidence-only',
            'limitations': ['Rendering is checked at checkpoints, not continuously.',
                            'This check does not establish matched conditions or a release result.'],
            'issues': issues}


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('folder', type=Path)
    args = parser.parse_args()
    result = verify(args.folder)
    print(json.dumps(result, indent=2))
    raise SystemExit(1 if result['issues'] else 0)
