import csv
import unittest
import json
import tempfile
from pathlib import Path

from diagnostic_compare import compare, decision, detail_overhead, export_comparison
from diagnostic_report import STANDBY_FIELDS


class DiagnosticComparisonTests(unittest.TestCase):
    def setUp(self):
        self.base = dict(fps=30, low1_fps=20, p99_ms=50, over_100_ms=10)

    def test_five_percent_boundary_and_stutter_improvement(self):
        candidate = dict(fps=28.5, low1_fps=19, p99_ms=45, over_100_ms=10)
        self.assertEqual(decision(self.base, candidate)[0], 'meets-numeric-thresholds')
        candidate['fps'] = 28.499
        self.assertEqual(decision(self.base, candidate), ('regression', ['fps']))
        candidate['fps'] = 28.5
        candidate['low1_fps'] = 18.999
        self.assertEqual(decision(self.base, candidate), ('regression', ['low1_fps']))

    def test_detail_overhead_limit_is_strict_for_both_metrics(self):
        after = dict(fps=29.7, low1_fps=19.8)
        self.assertEqual(detail_overhead(self.base, after)[1], ['fps', 'low1_fps'])
        after['fps'] = 29.701
        self.assertEqual(detail_overhead(self.base, after)[1], ['low1_fps'])
        after['low1_fps'] = 19.801
        self.assertEqual(detail_overhead(self.base, after), ('detail-overhead-below-1-percent', []))

    def test_stall_threshold_does_not_allow_worse_p99(self):
        candidate = dict(fps=29, low1_fps=20, p99_ms=50, over_100_ms=7)
        self.assertEqual(decision(self.base, candidate)[0], 'meets-numeric-thresholds')
        candidate['p99_ms'] = 50.001
        self.assertEqual(decision(self.base, candidate)[0], 'insufficient-pacing-improvement')

    def test_zero_stall_baseline_needs_p99_improvement_and_zero_stalls(self):
        baseline = dict(self.base, over_100_ms=0)
        candidate = dict(fps=29, low1_fps=20, p99_ms=45, over_100_ms=0)
        self.assertEqual(decision(baseline, candidate)[0], 'meets-numeric-thresholds')
        candidate['over_100_ms'] = 1
        self.assertEqual(decision(baseline, candidate)[0], 'insufficient-pacing-improvement')

    def test_real_inputs_require_six_distinct_runs_and_matching_weather(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            runs = [root / str(i) for i in range(6)]
            for path in runs:
                path.mkdir()
                def write(name, data):
                    (path / name).write_text(json.dumps(data), encoding='utf-8')
                write('conditions.json', {'profile': 'dlss', 'gpu': ['gpu'], 'source_sha256': {'save': 'abc'},
                                          'engine_sha256': 'original' if path in runs[:3] else 'candidate', 'reserve': 'default',
                                          'cache_selected_files_sha256': {'cache': 'abc'}})
                write('ending.json', {'session_finished': True, 'source_unchanged': True, 'reason': 'short-route-complete'})
                write('graphics.json', {'texture_detail': 'full', 'frame_generation': 'off', 'upscaler': 'dlss'})
                write('display-before.json', {'Width': 3840, 'Height': 2160})
                write('display-after.json', {'Width': 3840, 'Height': 2160})
                write('bench-plan.json', {'passes': [{'warmup': False, 'zone': 2}], 'route': {'track_sha256': 'track'}})
                (path / 'engine.stderr').write_text('small configuration profile off on=false\n')
                events = [('pass', '1', 1), ('phase', 'flight', 1000), ('checkpoint', 'quarter', 16000),
                          ('checkpoint', 'half', 31000), ('checkpoint', 'three_quarters', 46000), ('finish', 'flyover', 61000)]
                scenario = [dict(event=e, name=n, qpc_ticks=t, qpc_hz=1000, weather_hash=123, hour=12) for e,n,t in events]
                (path / 'scenario.jsonl').write_text(''.join(json.dumps(e) + '\n' for e in scenario))
                checkpoints = [dict(event=e, name=n, console_active='series-x', game_output=[2560,1440], queued=0, making=0,
                                    active_upscaler='dlss', internal=[1920,1080]) for e,n,_ in events[1:]]
                (path / 'pipelines.jsonl').write_text(''.join(json.dumps(e) + '\n' for e in checkpoints))
                header = 'qpc_ticks,qpc_hz,swap_chain,generated,gpu_busy_ms,cpu_busy_ms,render_sequence,host_draws_between_presents\n'
                rows = ''.join(f'{1000 + i*500},1000,1,0,,,{i+1},7000\n' for i in range(120))
                (path / 'presents.csv').write_text(header + rows)
            comparison = compare(runs[:3], runs[3:])
            self.assertEqual(comparison['status'], 'provisional')
            self.assertEqual(comparison['changed_factor'], 'engine_sha256')
            self.assertEqual(comparison['density']['heavy']['status'], 'meets-numeric-thresholds')
            self.assertEqual(comparison['density']['ultra']['status'], 'inconclusive')
            export_comparison(comparison, root / 'report')
            payload = json.loads((root / 'report/results.json').read_text(encoding='utf-8'))
            self.assertEqual(payload['status'], 'provisional')
            self.assertEqual(len(payload['comparison']['candidate_runs']), 3)
            self.assertEqual(payload['runs'][0]['metrics']['fps'], comparison['baseline_medians']['fps'])
            self.assertIsNone(payload['runs'][1]['metrics']['ultra_fps'])
            self.assertIn('Three-run medians', (root / 'report/index.html').read_text(encoding='utf-8'))
            with self.assertRaisesRegex(ValueError, 'different run folders'):
                compare(runs[:3], runs[:3])
            for index, run in enumerate(runs[3:]):
                metadata = run / 'conditions.json'
                metadata.write_text(metadata.read_text().replace('"default"', '"pool"'))
                with self.assertRaisesRegex(ValueError, 'mixed engine' if index < 2 else 'exactly one'):
                    compare(runs[:3], runs[3:])
            for run in runs[3:]:
                metadata = run / 'conditions.json'
                metadata.write_text(metadata.read_text().replace('"pool"', '"default"'))
            path = runs[-1] / 'scenario.jsonl'
            original = path.read_text()
            path.write_text(original.replace('"weather_hash": 123', '"weather_hash": 456'))
            with self.assertRaisesRegex(ValueError, 'conditions or weather'):
                compare(runs[:3], runs[3:])
            path.write_text(original)

            def configure(run, standby, detail, blocks):
                metadata = run / 'conditions.json'
                conditions = json.loads(metadata.read_text())
                conditions.update(standby=standby, detail=detail, engine_sha256='same')
                metadata.write_text(json.dumps(conditions))
                with (run / 'memory.csv').open('w', newline='') as stream:
                    writer = csv.writer(stream)
                    writer.writerow(['qpc_ticks', 'qpc_hz', 'card_used_mb', 'card_budget_mb', 'standby_mode', *STANDBY_FIELDS])
                    for t, flagged in [(1000, 0), (60000, blocks)]:
                        writer.writerow([t, 1000, 6777, 7200, standby.title(), 1, flagged, 0, 0, 0, 0, 0, 0])

            for run in runs:
                configure(run, 'report' if run in runs[:3] else 'guard', 'full', 0)
            self.assertEqual(compare(runs[:3], runs[3:])['numeric_result'], 'inconclusive-guard-not-observed')
            for run in runs[3:]:
                configure(run, 'guard', 'full', 10)
            self.assertEqual(compare(runs[:3], runs[3:])['numeric_result'], 'meets-numeric-thresholds')
            for run in runs:
                timing = run in runs[:3]
                configure(run, 'report', 'timing' if timing else 'full', 1)
                records = run / 'presents.csv'
                data = records.read_text()
                records.write_text(data.replace(',7000\n', ',\n') if timing else data.replace(',0,,,', ',0,12,14,'))
            result = compare(runs[:3], runs[3:])
            self.assertEqual(result['numeric_result'], 'detail-overhead-below-1-percent')
            self.assertIn('incremental', result['limitations'][-1])


if __name__ == '__main__':
    unittest.main()
