"""Compare three short diagnostic runs per side without claiming release validation."""

import argparse
from decimal import Decimal
import json
import statistics
from pathlib import Path

from diagnostic_report import METRICS, export, read_run
from verify_short_run import verify


def decision(before, after):
    """Apply the approved pacing tradeoff to unrounded median values."""
    b = {k: Decimal(str(v)) for k, v in before.items()}
    a = {k: Decimal(str(v)) for k, v in after.items()}
    if any(b[k] <= 0 or a[k] <= 0 for k in ('fps', 'low1_fps', 'p99_ms')):
        raise ValueError('FPS and frame times must be positive')
    if b['over_100_ms'] < 0 or a['over_100_ms'] < 0:
        raise ValueError('Stall counts must be nonnegative')
    regressed = [k for k in ('fps', 'low1_fps') if a[k] < b[k] * Decimal('0.95')]
    if regressed:
        return 'regression', regressed
    lost_fps = a['fps'] < b['fps'] or a['low1_fps'] < b['low1_fps']
    p99_better = a['p99_ms'] <= b['p99_ms'] * Decimal('0.90')
    stalls_better = b['over_100_ms'] > 0 and a['over_100_ms'] <= b['over_100_ms'] * Decimal('0.70')
    no_worsening = a['p99_ms'] <= b['p99_ms'] and a['over_100_ms'] <= b['over_100_ms']
    if lost_fps and not (no_worsening and (p99_better or stalls_better)):
        return 'insufficient-pacing-improvement', []
    return 'meets-numeric-thresholds', []


def percentage_changes(before, after):
    return {k: 100 * (after[k] - v) / v if v else None for k, v in before.items()}


def detail_overhead(before, after):
    """Time the extra per-frame fields against the common presentation clock."""
    failed = []
    for key in ('fps', 'low1_fps'):
        baseline, candidate = Decimal(str(before[key])), Decimal(str(after[key]))
        if baseline <= 0 or candidate <= 0:
            raise ValueError('FPS must be positive')
        if candidate <= Decimal('0.99') * baseline:
            failed.append(key)
    return ('detail-overhead-at-least-1-percent' if failed else 'detail-overhead-below-1-percent'), failed


def gather(paths):
    if len(paths) != 3 or len({p.resolve() for p in paths}) != 3:
        raise ValueError('Three distinct run folders are required')
    runs = []
    common = None
    variant = None
    for path in paths:
        check = verify(path)
        if check['issues']:
            raise ValueError(f'{path.name}: {", ".join(check["issues"])}')
        condition = json.loads((path / 'conditions.json').read_text(encoding='utf-8-sig'))
        graphics = json.loads((path / 'graphics.json').read_text(encoding='utf-8-sig'))
        plan = json.loads((path / 'bench-plan.json').read_text(encoding='utf-8-sig'))
        if not condition.get('gpu') or not condition.get('source_sha256') or not condition.get('cache_selected_files_sha256'):
            raise ValueError(f'{path.name}: missing hardware, save or cache evidence')
        current = {k: condition[k] for k in ('profile', 'gpu', 'source_sha256', 'cache_selected_files_sha256')}
        current['graphics'] = graphics
        current['track_sha256'] = plan['route']['track_sha256']
        scenario = [json.loads(s) for s in (path / 'scenario.jsonl').read_text(encoding='utf-8-sig').splitlines() if s]
        wanted = {('phase', 'flight'), ('checkpoint', 'quarter'), ('checkpoint', 'half'),
                  ('checkpoint', 'three_quarters'), ('finish', 'flyover')}
        checkpoints = [e for e in scenario if (e.get('event'), e.get('name')) in wanted]
        if len(checkpoints) != len(wanted) or any('weather_hash' not in e or 'hour' not in e for e in checkpoints):
            raise ValueError(f'{path.name}: missing weather or time checkpoints')
        current['weather_hours'] = [(e['event'], e['name'], e['weather_hash'], e['hour']) for e in checkpoints]
        if common is not None and common != current:
            raise ValueError(f'{path.name}: launch conditions or weather do not match')
        common = current
        run = read_run(path, path.name)
        settings = {k: condition.get(k) for k in ('engine_sha256', 'reserve', 'standby', 'detail')}
        if not settings['engine_sha256'] or settings['reserve'] not in ('default', 'pool'):
            raise ValueError(f'{path.name}: missing engine or reserve identity')
        if variant is not None and variant != settings:
            raise ValueError(f'{path.name}: mixed engine builds, memory settings or telemetry within one group')
        variant = settings
        if run['metrics']['sequence_integrity'] != 'no gaps observed':
            raise ValueError(f'{path.name}: render sequence integrity unavailable')
        if run['metrics']['low1_fps'] is None:
            raise ValueError(f'{path.name}: not enough rendered intervals for a 1% low')
        runs.append(run)
    return common, runs, variant


def compare(baseline, candidate):
    if {p.resolve() for p in baseline} & {p.resolve() for p in candidate}:
        raise ValueError('Baseline and candidate must use different run folders')
    base_conditions, base, control = gather(baseline)
    test_conditions, test, treatment = gather(candidate)
    if base_conditions != test_conditions:
        raise ValueError('Baseline and candidate conditions do not match')
    changed = [key for key in control if control[key] != treatment[key]]
    if len(changed) != 1:
        raise ValueError('Change exactly one of engine build, reserve, standby policy or telemetry detail')
    if changed == ['standby'] and None in (control['standby'], treatment['standby']):
        raise ValueError('Cannot compare an unrecorded standby policy')
    fields = ('fps', 'low1_fps', 'p99_ms', 'over_100_ms')
    medians = lambda runs: {k: statistics.median(r['metrics'][k] for r in runs) for k in fields}
    before, after = medians(base), medians(test)
    result, failed = decision(before, after)
    limitations = ['Checkpoint receipts do not prove continuous render state.',
                   'Only selected cache files have been independently verified.',
                   'Short diagnostics do not establish release gates.']
    if changed == ['detail']:
        if (control['detail'], treatment['detail']) != ('timing', 'full'):
            raise ValueError('Telemetry comparison requires timing baseline and full candidate')
        if any(r['metrics']['draw_counts_observed'] or r['metrics']['gpu_ms'] is not None
               or r['metrics']['cpu_ms'] is not None for r in base):
            raise ValueError('Timing baseline contains detailed telemetry')
        if any(r['metrics']['draw_counts_missing'] or r['metrics']['gpu_ms'] is None
               or r['metrics']['cpu_ms'] is None for r in test):
            raise ValueError('Full telemetry candidate lacks frame details')
        result, failed = detail_overhead(before, after)
        limitations.append('Only incremental frame detail overhead is measured. Both groups record presentation times and memory.')
    if changed == ['standby'] and 'guard' in (control['standby'], treatment['standby']):
        guarded = test if treatment['standby'] == 'guard' else base
        if any(not (r['metrics'].get('standby_extra_blocks') or r['metrics'].get('preflight_standby_extra_blocks'))
               for r in guarded):
            result = 'inconclusive-guard-not-observed' if not failed else result
    densities = {}
    for group in ('heavy', 'ultra'):
        all_runs = base + test
        if any(r['metrics'].get('draw_counts_missing', 1) > 0 or r['metrics'].get(group + '_samples', 0) < 100
               for r in all_runs):
            densities[group] = {'status': 'inconclusive', 'reason': 'Incomplete draw counts or fewer than 100 intervals in a run'}
            continue
        def group_medians(runs):
            return {k: statistics.median(r['metrics'][group + '_' + k] for r in runs) for k in fields}
        left, right = group_medians(base), group_medians(test)
        outcome, failures = decision(left, right)
        densities[group] = {'status': outcome, 'regressed': failures, 'baseline_medians': left,
                            'candidate_medians': right, 'change_pct': percentage_changes(left, right)}
    return {'status': 'provisional', 'numeric_result': result, 'regressed': failed,
            'changed_factor': changed[0], 'control': control, 'treatment': treatment,
            'limitations': limitations,
            'density': densities,
            'baseline_medians': before, 'candidate_medians': after, 'change_pct': percentage_changes(before, after),
            'baseline_runs': base, 'candidate_runs': test}


def export_comparison(result, out):
    groups = []
    for side in ('baseline', 'candidate'):
        runs = result[side + '_runs']
        metrics = {}
        for key, _, _ in METRICS:
            values = [r['metrics'].get(key) for r in runs]
            metrics[key] = statistics.median(values) if None not in values else None
        metrics['sequence_integrity'] = 'no gaps observed across three runs'
        metrics['standby_mode'] = runs[0]['metrics'].get('standby_mode')
        for group, details in result['density'].items():
            if details['status'] == 'inconclusive':
                for key in metrics:
                    if key.startswith(group + '_') and key != group + '_samples':
                        metrics[key] = None
        groups.append({'label': side.title(), 'metrics': metrics, 'context': runs[0]['context'],
                       'visual_status': 'rendering checkpoints verified in three runs'})
    return export(groups, out, comparison=result)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--baseline', nargs=3, type=Path, required=True)
    parser.add_argument('--candidate', nargs=3, type=Path, required=True)
    parser.add_argument('--out', type=Path, help='Write the median dashboard and all six individual summaries.')
    args = parser.parse_args()
    result = compare(args.baseline, args.candidate)
    if args.out:
        export_comparison(result, args.out)
    print(json.dumps(result, indent=2, allow_nan=False))
