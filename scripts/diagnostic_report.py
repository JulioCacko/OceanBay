"""Build an offline report from completed short diagnostic captures.

This reports individual flights. It does not certify matched conditions or release gates.
"""

import argparse
import base64
import csv
import html
import json
import math
import statistics
from pathlib import Path

from benchmark_pressure import flights, seconds, windows


DISPATCH_FIELDS = ('dlss_evaluated_total', 'upscale_failed_total', 'upscale_recovered_total')


def dispatch_metrics(real):
    """Measure cumulative changes between rendered presents, including transient fallback."""
    result = dict(dlss_evaluations=None, upscale_failures=None, native_recoveries=None,
                  dlss_longest_flat_ms=None, dlss_flat_intervals=None)
    if not any(r.get(k) for r in real for k in DISPATCH_FIELDS):
        return result
    if len(real) < 2:
        raise ValueError('Insufficient upscaler samples')
    counters = []
    for row in real:
        values = [row.get(k) for k in DISPATCH_FIELDS]
        if not all(v and v.isdecimal() for v in values):
            raise ValueError('Incomplete upscaler counters')
        current = tuple(map(int, values))
        if counters and any(a > b for a, b in zip(counters[-1], current)):
            raise ValueError('Upscaler counter reset during flight')
        counters.append(current)
    evaluated, failed, recovered = (b - a for a, b in zip(counters[0], counters[-1]))
    result.update(dlss_evaluations=evaluated, upscale_failures=failed, native_recoveries=recovered)
    # A flat interval can reflect scheduling. Only a failed dispatch or native
    # recovery is direct evidence of a reconstruction problem.
    if counters[-1][0]:
        longest = flat = 0
        start = int(real[0]['qpc_ticks'])
        for previous, current, row in zip(counters, counters[1:], real[1:]):
            tick = int(row['qpc_ticks'])
            if previous[0] == current[0]:
                flat += 1
                longest = max(longest, tick - start)
            else:
                start = tick
        result.update(dlss_longest_flat_ms=1000 * longest / int(real[0]['qpc_hz']), dlss_flat_intervals=flat)
    return result


def summarize(rows):
    real = [r for r in rows if r['generated'] == '0']
    if len(real) < 2 or any(r['generated'] not in ('0', '1') for r in rows):
        raise ValueError('Missing or invalid rendered frame records')
    hz = int(real[0]['qpc_hz'])
    chain = real[0]['swap_chain']
    if hz <= 0 or not chain or any(int(r['qpc_hz']) != hz or r['swap_chain'] != chain for r in real):
        raise ValueError('Inconsistent presentation clock or swap chain')
    ticks = [int(r['qpc_ticks']) for r in real]
    sequences = [r.get('render_sequence', '') for r in real]
    if any(sequences):
        if not all(s.isdecimal() and int(s) > 0 for s in sequences):
            raise ValueError('Invalid or missing render sequence')
        ids = [int(s) for s in sequences]
        if any(b != a + 1 for a, b in zip(ids, ids[1:])):
            raise ValueError('Dropped or reordered rendered frame records')
    gaps = [(b - a) * 1000 / hz for a, b in zip(ticks, ticks[1:])]
    if min(gaps) <= 0:
        raise ValueError('Presentation timestamps must increase')
    ordered = sorted(gaps)
    n = len(ordered)
    slow = math.ceil(n / 100)
    def timing(field):
        vals = [float(r[field]) for r in real if r.get(field, '').strip()]
        if any(not math.isfinite(x) or x < 0 for x in vals):
            raise ValueError(f'Invalid timing in {field}')
        return statistics.median(vals) if vals else None
    return {
        'frames': len(real), 'intervals': n,
        'fps': 1000 * n / sum(gaps),
        'low1_fps': 1000 * slow / sum(ordered[-slow:]) if n >= 100 else None,
        'p99_ms': ordered[math.ceil(n * .99) - 1],
        'worst_ms': ordered[-1], 'over_100_ms': sum(g > 100 for g in gaps),
        'over_50_ms': sum(g > 50 for g in gaps),
        'within_40_pct': 100 * sum(g <= 40 for g in gaps) / n,
        'gpu_ms': timing('gpu_busy_ms'), 'cpu_ms': timing('cpu_busy_ms'),
        'unsent_ms': timing('card_wait_unsent_ms'), 'sent_ms': timing('card_wait_sent_ms'),
        'draws_per_frame': None, 'sequence_integrity': 'no gaps observed' if any(sequences) else 'unavailable',
        **dispatch_metrics(real),
    }


def density(rows):
    """Assign each existing rendered interval to the later frame's draw bucket."""
    real = [row for row in rows if row['generated'] == '0']
    buckets = {'heavy': [], 'ultra': []}
    missing = 0
    observed = []
    hz = int(real[0]['qpc_hz'])
    for before, after in zip(real, real[1:]):
        raw = after.get('host_draws_between_presents', '').strip()
        if not raw:
            missing += 1
            continue
        if not raw.isdecimal():
            raise ValueError('Invalid per-frame draw count')
        draws = int(raw)
        observed.append(draws)
        group = 'ultra' if draws > 8500 else 'heavy' if draws >= 6500 else None
        if group:
            buckets[group].append((int(after['qpc_ticks']) - int(before['qpc_ticks'])) * 1000 / hz)
    result = {'draw_counts_missing': missing, 'draw_counts_observed': len(observed),
              'draws_per_frame': statistics.mean(observed) if observed else None}
    for group, gaps in buckets.items():
        ordered = sorted(gaps)
        result[group + '_samples'] = len(gaps)
        result[group + '_fps'] = 1000 * len(gaps) / sum(gaps) if gaps else None
        slow = math.ceil(len(gaps) / 100)
        result[group + '_low1_fps'] = 1000 * slow / sum(ordered[-slow:]) if len(gaps) >= 100 else None
        result[group + '_p99_ms'] = ordered[math.ceil(len(gaps) * .99) - 1] if gaps else None
        result[group + '_over_100_ms'] = sum(g > 100 for g in gaps) if gaps else None
    return result


STANDBY_FIELDS = tuple('standby_' + gate + '_' + reason
                       for gate in ('pass', 'deny') for reason in ('allow', 'vram', 'commit', 'unknown'))


def memory_metrics(samples):
    """Use only samples inside the flight. Deltas exclude the partial intervals at each edge."""
    used = [int(r['card_used_mb']) for r in samples]
    budgets = [int(r['card_budget_mb']) for r in samples]
    if any(x < 0 for x in used) or any(x <= 0 for x in budgets):
        raise ValueError('Invalid VRAM sample or missing budget')
    excess = [max(0, u - b) for u, b in zip(used, budgets)]
    margin = [int(r['commit_margin_mb']) for r in samples if r.get('commit_margin_mb')]
    shared = [int(r['shared_used_mb']) for r in samples if r.get('shared_used_mb')]
    if any(x < 0 for x in margin + shared):
        raise ValueError('Invalid memory sample')
    result = dict(memory_samples=len(samples), peak_vram_mb=max(used, default=None),
                  peak_over_budget_mb=max(excess, default=None), peak_shared_mb=max(shared, default=None),
                  over_budget_pct=100 * sum(x > 0 for x in excess) / len(samples) if samples else None,
                  min_commit_margin_mb=min(margin, default=None), standby_mode=None,
                  standby_coverage_s=None, standby_requests=None, standby_extra_blocks=None,
                  standby_unknown=None, **dict.fromkeys(STANDBY_FIELDS))
    if not samples or all('standby_mode' not in r for r in samples):
        return result
    modes = {r.get('standby_mode') for r in samples}
    if len(modes) != 1 or not modes <= {'Guard', 'Report', 'Off'}:
        raise ValueError('Inconsistent or unknown standby mode')
    result['standby_mode'] = modes.pop()
    if result['standby_mode'] == 'Off' or len(samples) < 2:
        return result
    ticks = [int(r['qpc_ticks']) for r in samples]
    hz = int(samples[0]['qpc_hz'])
    if hz <= 0 or any(int(r['qpc_hz']) != hz for r in samples) or any(b <= a for a, b in zip(ticks, ticks[1:])):
        raise ValueError('Invalid memory sample clock')
    result['standby_coverage_s'] = (ticks[-1] - ticks[0]) / hz
    for key in STANDBY_FIELDS:
        values = [r.get(key) for r in samples]
        if not all(v and v.isdecimal() for v in values):
            raise ValueError(f'Missing or invalid counter {key}')
        values = list(map(int, values))
        if any(b < a for a, b in zip(values, values[1:])):
            raise ValueError(f'Counter reset during flight: {key}')
        result[key] = values[-1] - values[0]
    result['standby_requests'] = sum(result[k] for k in STANDBY_FIELDS)
    result['standby_extra_blocks'] = result['standby_pass_vram'] + result['standby_pass_commit']
    result['standby_unknown'] = result['standby_pass_unknown'] + result['standby_deny_unknown']
    return result


def aligned_frames(frames, samples, begin):
    """Attach the last known memory sample without looking ahead or interpolating."""
    last = None
    last_counters = None
    pos = 0
    for row in frames:
        if row['generated'] != '0':
            continue
        now = seconds(row)
        while pos < len(samples) and seconds(samples[pos]) <= now:
            pos += 1
        memory = samples[pos - 1] if pos else None
        age = now - seconds(memory) if memory else None
        if age is not None and age > 2:
            memory = None
        counters = tuple(int(row[k]) for k in DISPATCH_FIELDS) if row.get(DISPATCH_FIELDS[0]) else None
        deltas = (None,) * 3
        if counters is not None and last_counters is not None:
            deltas = tuple(b - a for a, b in zip(last_counters, counters))
        last_counters = counters
        yield {
            'elapsed_ms': round((now - begin) * 1000, 4),
            'frame_ms': None if last is None else round((now - last) * 1000, 4),
            **{k: row.get(k) or None for k in ('qpc_ticks', 'qpc_hz', 'render_sequence', 'guest_frame',
                                               'host_draws_between_presents', 'gpu_busy_ms', 'cpu_busy_ms',
                                               'card_wait_unsent_ms', 'card_wait_sent_ms', *DISPATCH_FIELDS)},
            'sample_age_ms': round(age * 1000, 4) if memory else None,
            'budget_headroom_mb': int(memory['card_budget_mb']) - int(memory['card_used_mb']) if memory else None,
            'dlss_evaluations': deltas[0], 'upscale_failures': deltas[1], 'native_recoveries': deltas[2],
            **{k: memory.get(k) if memory else None for k in ('card_used_mb', 'card_budget_mb', 'shared_used_mb')},
        }
        last = now


def read_run(folder, label, *, include_frames=False):
    intervals = list(flights(folder))
    selected = [(s, a, b) for s, a, b in intervals if not s['warmup']]
    if len(selected) != 1 or selected[0][0]['zone'] != 2:
        raise ValueError(f'{label}: expected exactly one completed downtown flight')
    _, begin, end = selected[0]
    if not 59 <= end - begin <= 62:
        raise ValueError(f'{label}: expected a 60-second flight')
    frames = next(windows(folder / 'presents.csv', selected))
    result = summarize(frames)
    result.update(density(frames))
    memory_path = folder / 'memory.csv'
    samples, startup = [], []
    if memory_path.exists():
        startup, samples = windows(memory_path, [(None, 0, begin), *selected])
    result.update(memory_metrics(samples))
    # The worker often stops requesting spares once the card is over budget.
    # Keep loading activity separate from the timed flight.
    prior = memory_metrics(startup) if startup and 'standby_mode' in startup[0] else {}
    for key in ('standby_requests', 'standby_extra_blocks', 'standby_coverage_s', 'standby_unknown'):
        result['preflight_' + key] = prior.get(key)
    log = folder / 'engine.stderr'
    capture_active = (folder / 'shots/shots.json').is_file()
    if log.exists():
        reduced = False
        with log.open(encoding='utf-8-sig', errors='replace') as stream:
            for line in stream:
                reduced |= 'small configuration profile: streamed textures at step' in line
                capture_active |= 'benchmark shots: a picture of the output' in line or 'shown snapshots: the pictures' in line
        visual_status = 'automatic texture reduction observed' if reduced else 'texture reduction not observed in log'
    else:
        visual_status = 'visual settings not verified'
    condition_file = folder / 'conditions.json'
    if condition_file.exists():
        condition = json.loads(condition_file.read_text(encoding='utf-8-sig'))
        if condition.get('purpose') == 'screenshots':
            raise ValueError('Screenshot replays cannot supply performance results')
        context = {key: condition.get(key) for key in ('profile', 'reserve', 'gpu', 'engine_sha256', 'standby', 'detail')}
    else:
        context = None
    run = {'label': label, 'duration_s': end - begin, 'metrics': result, 'capture_active': capture_active,
           'visual_status': visual_status, 'context': context}
    if include_frames:
        run['timeline'] = list(aligned_frames(frames, samples, begin))
    return run


METRICS = [('fps', 'Rendered FPS', 'FPS'), ('low1_fps', '1% low', 'FPS'),
           ('p99_ms', 'P99 frame time', 'ms'), ('worst_ms', 'Worst frame time', 'ms'),
           ('over_50_ms', 'Frames over 50 ms', ''),
           ('over_100_ms', 'Frames over 100 ms', ''), ('within_40_pct', 'Frames within 40 ms', '%'),
           ('gpu_ms', 'Median GPU busy', 'ms'), ('cpu_ms', 'Median CPU busy', 'ms'),
           ('unsent_ms', 'Median GPU wait before submission', 'ms'), ('sent_ms', 'Median GPU wait after submission', 'ms'),
           ('dlss_evaluations', 'Successful DLSS evaluations', ''),
           ('upscale_failures', 'Failed upscaler dispatches', ''),
           ('native_recoveries', 'Native color recoveries', ''),
           ('dlss_flat_intervals', 'Intervals without a new DLSS evaluation', ''),
           ('dlss_longest_flat_ms', 'Longest unchanged DLSS counter', 'ms'),
           ('peak_vram_mb', 'Peak sampled VRAM', 'MiB'), ('peak_over_budget_mb', 'Peak sampled budget excess', 'MiB'),
           ('over_budget_pct', 'VRAM samples over budget', '%'), ('peak_shared_mb', 'Peak sampled shared memory', 'MiB'),
           ('min_commit_margin_mb', 'Minimum sampled commit headroom', 'MiB'),
           ('standby_coverage_s', 'Standby observation window', 's'),
           ('standby_requests', 'Spare texture heap requests', ''),
           ('standby_extra_blocks', 'Existing approvals flagged by standby guard', ''),
           ('standby_pass_vram', 'Flagged for VRAM headroom', ''),
           ('standby_pass_commit', 'Flagged for commit headroom', ''),
           ('standby_unknown', 'Inconclusive standby checks', ''),
           ('preflight_standby_requests', 'Preflight spare heap requests', ''),
           ('preflight_standby_extra_blocks', 'Preflight approvals flagged by guard', ''),
           ('draws_per_frame', 'Host draws between guest presents', ''),
           ('draw_counts_missing', 'Intervals without draw counts', ''),
           ('heavy_samples', 'Heavy scene intervals', ''),
           ('heavy_fps', 'Heavy scene rendered FPS', 'FPS'), ('heavy_low1_fps', 'Heavy scene 1% low', 'FPS'), ('heavy_p99_ms', 'Heavy scene P99', 'ms'),
           ('heavy_over_100_ms', 'Heavy scene frames over 100 ms', ''),
           ('ultra_samples', 'Ultra-dense scene intervals', ''),
           ('ultra_fps', 'Ultra-dense scene rendered FPS', 'FPS'), ('ultra_low1_fps', 'Ultra-dense scene 1% low', 'FPS'), ('ultra_p99_ms', 'Ultra-dense scene P99', 'ms'),
           ('ultra_over_100_ms', 'Ultra-dense scene frames over 100 ms', '')]


def value(v):
    if v is None:
        return 'Unavailable'
    return str(v) if isinstance(v, int) else f'{v:.2f}'


def frame_plot(run, color):
    points = [p for p in run.get('timeline', []) if p['frame_ms'] is not None]
    if not points:
        return ''
    scale = max(110, math.ceil(max(p['frame_ms'] for p in points) / 10) * 10)
    def y(ms):
        return 154 - 140 * ms / scale
    def x(p):
        return 60 + 910 * p['elapsed_ms'] / (run['duration_s'] * 1000)
    path = ' '.join(f'{x(p):.2f},{y(p["frame_ms"]):.2f}' for p in points)
    guides = ''.join(f'<path d="M60 {y(ms)}H970" stroke="#947c9f" stroke-dasharray="5 5"/>'
                     f'<text x="3" y="{y(ms)+4}">{ms} ms</text>' for ms in (40, 100))
    hits = ''.join(f'<circle cx="{x(p)}" cy="{y(p["frame_ms"])}" r="4" fill="#ffae82">'
                   f'<title>{p["elapsed_ms"]/1000:.2f} s · {p["frame_ms"]:.2f} ms</title></circle>'
                   for p in points if p['frame_ms'] > 100)
    return (f'<section data-title="rendered frame time pacing stutter vram budget dlss" style="grid-column:1/-1">'
            f'<h2>{html.escape(run["label"])} · Rendered frame time</h2>'
            f'<svg viewBox="0 0 1000 182" width="100%" fill="#efd6e8" font-size="13" role="img" '
            f'aria-label="Frame times in milliseconds over the flight">{guides}'
            f'<polyline fill="none" stroke="{color}" stroke-width="1.4" points="{path}"/>{hits}'
            f'<text x="60" y="177">0 s</text><text x="970" y="177" text-anchor="end">{run["duration_s"]:.1f} s</text>'
            '</svg>' + hitch_table(points) + '</section>')


def hitch_table(points):
    """Keep the snapshot age visible. A co-occurring sample cannot explain a hitch."""
    hitches = [p for p in points if p['frame_ms'] > 100]
    if not hitches:
        return '<p>No rendered frame intervals over 100 ms.</p>'
    columns = [('Elapsed (s)', 'elapsed_ms', 1000), ('Frame (ms)', 'frame_ms', 1),
               ('GPU busy (ms)', 'gpu_busy_ms', 1), ('CPU busy (ms)', 'cpu_busy_ms', 1),
               ('Budget left (MiB)', 'budget_headroom_mb', 1), ('Shared (MiB)', 'shared_used_mb', 1),
               ('Sample age (ms)', 'sample_age_ms', 1), ('DLSS evaluations', 'dlss_evaluations', 1),
               ('Dispatch failures', 'upscale_failures', 1), ('Recoveries', 'native_recoveries', 1)]
    headers = ''.join(f'<th scope="col">{title}</th>' for title, _, _ in columns)
    def cell(v, scale):
        if v is None:
            return '—'
        return f'{float(v)/scale:.2f}' if scale != 1 or '.' in str(v) else str(int(v))
    rows = ''.join('<tr>' + ''.join(f'<td>{cell(p.get(key), scale)}</td>' for _, key, scale in columns)
                   + '</tr>' for p in sorted(hitches, key=lambda p: -p['frame_ms']))
    return (f'<details><summary style="cursor:pointer">{len(hitches)} intervals over 100 ms</summary>'
            '<p>Negative headroom means usage exceeded the sampled budget. Each row shows the latest prior '
            'memory reading and changes in dispatch counters between presents. A dash means data was unavailable.</p>'
            '<div style="overflow:auto;max-height:22rem"><table style="text-align:right;border-spacing:14px 8px">'
            f'<thead><tr>{headers}</tr></thead><tbody>{rows}</tbody></table></div></details>')


COLORS = ['#ff77b8', '#aab4f5', '#edb872', '#8ccdd3']


def export(runs, out, *, comparison=None):
    out.mkdir(parents=True, exist_ok=True)
    warning = 'Individual short runs. Matched conditions and release gates are unverified.'
    if any(r.get('capture_active') for r in runs):
        warning = 'Exploratory only. Screenshot capture was active during measurement and may have affected frame times.'
    if comparison:
        warning = (f'Three-run medians · {comparison["changed_factor"]} · {comparison["numeric_result"]}. '
                   'Short diagnostics only. Release gates remain unverified.')
    payload = {'schema': 'oceanbay-diagnostic-report-v1', 'status': 'exploratory',
               'warning': warning,
               'runs': [{k: v for k, v in r.items() if k != 'timeline'} for r in runs]}
    if comparison:
        payload.update(status='provisional', comparison=comparison)
    if any(r.get('timeline') for r in runs):
        with (out / 'frames.csv').open('w', encoding='utf-8', newline='') as stream:
            first = next(r['timeline'][0] for r in runs if r.get('timeline'))
            writer = csv.DictWriter(stream, fieldnames=['run', *first])
            writer.writeheader()
            for run in runs:
                writer.writerows({'run': run['label'], **p} for p in run.get('timeline', []))
    (out / 'results.json').write_text(json.dumps(payload, indent=2, allow_nan=False) + '\n', encoding='utf-8')
    with (out / 'results.csv').open('w', encoding='utf-8', newline='') as stream:
        writer = csv.writer(stream)
        writer.writerow(['run', 'metric', 'value', 'unit'])
        for run in runs:
            for key, title, unit in METRICS:
                writer.writerow([run['label'], title, run['metrics'].get(key), unit])
    integrity = ', '.join(f'{r["label"]}: {r["metrics"]["sequence_integrity"]}' for r in runs)
    visuals = '; '.join(f'{r["label"]}: {r.get("visual_status", "visual settings not verified")}' for r in runs)
    contexts = '; '.join(f'{r["label"]}: {r["context"].get("profile") or "unknown profile"}, '
                         f'standby {r["metrics"].get("standby_mode") or "unavailable"}, '
                         f'{", ".join(r["context"].get("gpu") or ["unknown GPU"])}'
                         if r.get('context') else f'{r["label"]}: profile and hardware unavailable'
                         for r in runs)
    coverage = '; '.join(f'{r["label"]}: heavy {r["metrics"].get("heavy_samples", 0)}, '
                         f'ultra-dense {r["metrics"].get("ultra_samples", 0)}, '
                         f'missing draws {r["metrics"].get("draw_counts_missing", "unknown")}' for r in runs)
    sections = [frame_plot(run, COLORS[i % len(COLORS)]) for i, run in enumerate(runs)]
    for key, title, unit in METRICS:
        maximum = max((r['metrics'].get(key) or 0 for r in runs), default=0)
        bars = []
        for i, r in enumerate(runs):
            v = r['metrics'].get(key)
            width = 0 if v is None or maximum == 0 else 100 * v / maximum
            bars.append(f'<div class="row"><span>{html.escape(r["label"])}</span><i><b style="width:{width:.2f}%;background:{COLORS[i % len(COLORS)]}"></b></i><strong>{value(v)} {html.escape(unit)}</strong></div>')
        sections.append(f'<section data-title="{html.escape(title.lower(), quote=True)}"><h2>{html.escape(title)}</h2>{"".join(bars)}</section>')
    logo_path = Path(__file__).resolve().parents[1] / 'assets/brand/oceanbay-horizontal.png'
    logo = base64.b64encode(logo_path.read_bytes()).decode('ascii')
    page = '''<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width"><title>OceanBay diagnostics</title><style>
body{background:#21122c;color:#fff5fb;font:16px system-ui;margin:3vw}.logo{width:260px;height:auto;display:block;margin-bottom:18px}h1{margin-bottom:.3em}p{color:#e0cada}input{background:#2d1938;color:white;border:1px solid #a86e99;border-radius:8px;padding:12px;width:min(28em,90%)}main{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(380px,100%),1fr));gap:16px;margin-top:22px}section{background:#2d1938;border:1px solid #704366;border-radius:12px;padding:18px}h2{font-size:16px;color:#ff91c4}.row{display:grid;grid-template-columns:minmax(100px,1fr) 2fr auto;gap:10px;align-items:center;margin:10px 0}i{background:#4a3653;height:12px;border-radius:8px}b{display:block;background:#ff77b8;height:12px;border-radius:8px}strong{font-size:13px}footer{margin-top:25px;color:#d3bccc}</style><img class="logo" alt="OceanBay" src="data:image/png;base64,''' + logo + '''"><h1>Performance diagnostics</h1><p>''' + html.escape(warning) + '''</p><p>''' + html.escape(contexts) + '''</p><p>''' + html.escape(visuals) + '''</p><label>Filter metrics <input id="filter" type="search" placeholder="FPS, VRAM, frame time"></label><main>''' + ''.join(sections) + '''</main><footer>Unavailable counters are never inferred. VRAM values are periodic samples. Standby report mode records decisions without refusing heaps. Preflight covers loading before the timed route. Density uses host draws observed between guest presents. Bucket samples: ''' + html.escape(coverage) + '''. Render sequence integrity: ''' + html.escape(integrity) + '''. See results.json and results.csv for raw summaries.</footer><script>document.querySelector('#filter').addEventListener('input',e=>document.querySelectorAll('section').forEach(s=>s.hidden=!s.dataset.title.includes(e.target.value.toLowerCase())))</script></html>'''
    (out / 'index.html').write_text(page, encoding='utf-8')

    # Pillow is optional; the HTML and data exports remain usable without it.
    try:
        from PIL import Image, ImageDraw, ImageFont
    except ImportError:
        return False
    visible = [(k, title, unit) for k, title, unit in METRICS if any(r['metrics'].get(k) is not None for r in runs)]
    height = 65 + 32 * len(runs)
    image = Image.new('RGB', (2400, 345 + height * math.ceil(len(visible) / 2)), '#21122c')
    draw = ImageDraw.Draw(image)
    try:
        title_font = ImageFont.truetype('arial.ttf', 42)
        font = ImageFont.truetype('arial.ttf', 23)
    except OSError:
        title_font = font = ImageFont.load_default()
    mark = Image.open(logo_path).convert('RGBA')
    mark.thumbnail((320, 92))
    image.paste(mark, (55, 28), mark)
    draw.text((55, 125), 'Performance diagnostics', fill='#fff5fb', font=title_font)
    draw.text((55, 185), warning, fill='#e0cada', font=font)
    modes = '   /   '.join(f'{r["label"][:22]} · {r["metrics"].get("standby_mode") or "unavailable"}' for r in runs)
    draw.text((55, 220), 'Standby: ' + modes, fill='#e0cada', font=font)
    if any('automatic texture reduction observed' == r.get('visual_status') for r in runs):
        draw.text((55, 255), 'Warning: automatic texture reduction observed in at least one run.', fill='#ffc77d', font=font)
    else:
        draw.text((55, 255), 'Metrics unavailable in all runs are omitted. Standby report mode only records decisions.', fill='#e0cada', font=font)
    for index, (key, title, unit) in enumerate(visible):
        x = 55 + (index % 2) * 1180
        y = 310 + (index // 2) * height
        draw.text((x, y), title, fill='#ff91c4', font=font)
        y += 36
        maximum = max((r['metrics'].get(key) or 0 for r in runs), default=0)
        for i, run in enumerate(runs[:4]):
            v = run['metrics'].get(key)
            width = 0 if v is None or maximum == 0 else int(570 * v / maximum)
            draw.text((x, y), run['label'][:20], fill='#fff5fb', font=font)
            draw.rounded_rectangle((x + 310, y + 5, x + 880, y + 19), 7, fill='#4a3653')
            if width:
                draw.rounded_rectangle((x + 310, y + 5, x + 310 + width, y + 19), 7, fill=COLORS[i])
            draw.text((x + 904, y), f'{value(v)} {unit}', fill='#fff5fb', font=font)
            y += 32
    image.save(out / 'summary.png')
    return True


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--run', nargs=2, action='append', required=True, metavar=('LABEL', 'FOLDER'))
    parser.add_argument('--out', type=Path, required=True)
    args = parser.parse_args()
    if len(args.run) > 4:
        parser.error('At most four runs fit in the PNG summary')
    if len({label for label, _ in args.run}) != len(args.run):
        parser.error('Run labels must be unique')
    png = export([read_run(Path(folder), label, include_frames=True) for label, folder in args.run], args.out)
    if not png:
        print('PNG unavailable: install Pillow to generate the image.')


if __name__ == '__main__':
    main()
