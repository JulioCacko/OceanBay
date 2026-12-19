import csv
import json
import tempfile
import unittest
from pathlib import Path

from diagnostic_report import STANDBY_FIELDS, aligned_frames, density, export, hitch_table, memory_metrics, read_run, summarize


def row(tick, generated='0', **changes):
    value = dict(qpc_ticks=str(tick), qpc_hz='1000', swap_chain='1234', generated=generated,
                 gpu_busy_ms='', cpu_busy_ms='', card_wait_unsent_ms='', card_wait_sent_ms='')
    return value | changes


class DiagnosticReportTests(unittest.TestCase):
    def test_dispatch_progress_survives_a_transient_failure_and_generated_frames(self):
        def sample(t, success, failed=2, recovered=1):
            return row(t, dlss_evaluated_total=str(success), upscale_failed_total=str(failed),
                       upscale_recovered_total=str(recovered))
        records = [sample(0, 10), sample(30, 11), row(40, '1'), sample(60, 11, 3, 2),
                   sample(95, 11, 3, 2), sample(130, 13, 3, 2)]
        result = summarize(records)
        self.assertEqual((result['dlss_evaluations'], result['upscale_failures'], result['native_recoveries']), (3, 1, 1))
        self.assertEqual((result['dlss_flat_intervals'], result['dlss_longest_flat_ms']), (2, 65))
        with self.assertRaisesRegex(ValueError, 'reset'):
            summarize(records + [sample(170, 1)])
        with self.assertRaisesRegex(ValueError, 'Incomplete'):
            summarize(records + [row(170)])
        self.assertIsNone(summarize([row(0), row(30)])['dlss_evaluations'])

    def sample(self, tick, **fields):
        return dict.fromkeys(STANDBY_FIELDS, '0') | dict(qpc_ticks=str(tick), qpc_hz='1000',
            standby_mode='Report', card_used_mb='7000', card_budget_mb='7100',
            shared_used_mb='333', commit_margin_mb='2500') | fields

    def test_standby_counts_are_within_flight_deltas(self):
        first = self.sample(0, standby_pass_vram='20', standby_pass_allow='45')
        last = self.sample(2000, standby_pass_vram='23', standby_pass_allow='46', standby_pass_commit='4',
                           standby_deny_vram='11', standby_deny_unknown='2', card_used_mb='7400', commit_margin_mb='0')
        m = memory_metrics([first, last])
        self.assertEqual((m['standby_requests'], m['standby_extra_blocks'], m['standby_unknown']), (21, 7, 2))
        self.assertEqual((m['standby_coverage_s'], m['peak_over_budget_mb'], m['over_budget_pct']), (2, 300, 50))
        self.assertEqual(m['min_commit_margin_mb'], 0)

    def test_old_disabled_and_single_sample_are_unavailable(self):
        old = dict(card_used_mb='222', card_budget_mb='1024')
        for samples in [[], [old, old], [self.sample(0)], [self.sample(t, standby_mode='Off') for t in (1, 2)]]:
            self.assertIsNone(memory_metrics(samples)['standby_requests'])
        self.assertEqual(memory_metrics([self.sample(1), self.sample(2)])['standby_requests'], 0)

    def test_invalid_standby_observations_fail(self):
        first = self.sample(1, standby_pass_allow='1')
        for changes in ({'standby_pass_allow': '0'}, {'standby_pass_commit': ''}, {'qpc_hz': '9'},
                        {'standby_mode': 'Guard'}, {'card_budget_mb': '0'}, {'qpc_ticks': '1'}):
            with self.subTest(changes=changes), self.assertRaises(ValueError):
                memory_metrics([first, first | {'qpc_ticks': '2'} | changes])

    def test_waits_and_strict_50_ms_threshold_use_rendered_frames(self):
        result = summarize([row(0), row(50, card_wait_unsent_ms='2'), row(70, '1', card_wait_sent_ms='9'),
                            row(101, card_wait_unsent_ms='4', card_wait_sent_ms='1')])
        self.assertEqual((result['over_50_ms'], result['unsent_ms'], result['sent_ms']), (1, 3, 1))

    def test_aligned_frames_never_use_future_or_stale_memory(self):
        frames = [row(0), row(60, '1'), row(101), row(2100), row(2101)]
        timeline = list(aligned_frames(frames, [self.sample(100)], 0))
        self.assertEqual([p['frame_ms'] for p in timeline], [None, 101, 1999, 1])
        self.assertEqual([p['sample_age_ms'] for p in timeline], [None, 1, 2000, None])
        self.assertEqual([p['card_used_mb'] for p in timeline], [None, '7000', '7000', None])
        self.assertEqual([p['budget_headroom_mb'] for p in timeline], [None, 100, 100, None])

    def test_hitches_use_signed_headroom_and_dispatch_deltas(self):
        frames = [row(t, dlss_evaluated_total=str(good), upscale_failed_total=str(bad), upscale_recovered_total=str(bad))
                  for t, good, bad in [(0, 30, 2), (100, 31, 2), (207, 31, 3)]]
        timeline = list(aligned_frames(frames, [self.sample(200, card_used_mb='7400')], 0))
        self.assertIsNone(timeline[0]['upscale_failures'])
        self.assertEqual(timeline[1]['dlss_evaluations'], 1)
        self.assertEqual(timeline[2]['upscale_failures'], 1)
        self.assertEqual(timeline[2]['native_recoveries'], 1)
        table = hitch_table(timeline[1:])
        self.assertIn('<td>-300</td>', table)
        self.assertIn('<td>7.00</td>', table)
        self.assertEqual(table.count('<tr>'), 2)

    def test_preflight_and_timed_standby_deltas_are_separate(self):
        with tempfile.TemporaryDirectory() as directory:
            folder = Path(directory)
            (folder / 'bench-plan.json').write_text(json.dumps({'passes': [{'zone': 2, 'warmup': False}]}))
            events = [('pass', '1', 1), ('phase', 'flight', 3000), ('finish', 'flyover', 63000)]
            (folder / 'scenario.jsonl').write_text(''.join(
                json.dumps(dict(event=e, name=n, qpc_ticks=t, qpc_hz=1000)) + '\n' for e, n, t in events))
            def write_csv(name, rows):
                with (folder / name).open('w', newline='') as stream:
                    writer = csv.DictWriter(stream, fieldnames=rows[0])
                    writer.writeheader()
                    writer.writerows(rows)
            write_csv('memory.csv', [self.sample(t, standby_pass_vram=str(v)) for t, v in
                                     [(1, 1), (1000, 10), (3000, 20), (4000, 23), (63000, 29)]])
            write_csv('presents.csv', [row(3000), row(3030), row(3160)])
            run = read_run(folder, '<test>', include_frames=True)
            self.assertEqual(run['metrics']['preflight_standby_extra_blocks'], 9)
            self.assertEqual(run['metrics']['standby_extra_blocks'], 3)
            export([run], folder / 'output')
            with (folder / 'output/frames.csv').open(newline='') as stream:
                self.assertEqual(len(list(csv.DictReader(stream))), 3)
            page = (folder / 'output/index.html').read_text(encoding='utf-8')
            self.assertIn('<polyline', page)
            self.assertIn('130.00 ms</title>', page)
            self.assertNotIn('<test>', page)
            (folder / 'engine.stderr').write_text('benchmark shots: a picture of the output\n')
            self.assertTrue(read_run(folder, 'legacy')['capture_active'])
            (folder / 'conditions.json').write_text(json.dumps({'purpose': 'screenshots'}))
            with self.assertRaisesRegex(ValueError, 'cannot supply performance'):
                read_run(folder, 'replay')

    def test_rendered_gaps_skip_generated_frames_and_preserve_boundaries(self):
        result = summarize([row(0), row(20, '1'), row(40), row(140), row(241)])
        self.assertEqual(result['intervals'], 3)
        self.assertEqual(result['over_100_ms'], 1)
        self.assertAlmostEqual(result['within_40_pct'], 100 / 3)
        self.assertEqual(result['p99_ms'], 101)
        self.assertIsNone(result['low1_fps'])
        self.assertIsNone(result['draws_per_frame'])

    def test_one_percent_low_uses_mean_of_slowest_intervals(self):
        ticks = [0]
        for interval in [10] * 99 + [20, 40]:
            ticks.append(ticks[-1] + interval)
        result = summarize([row(t) for t in ticks])
        self.assertAlmostEqual(result['low1_fps'], 1000 / 30)

    def test_invalid_sequences_fail(self):
        for rows in ([row(0), row(0)], [row(0), row(1, swap_chain='other')],
                     [row(0), row(1, qpc_hz='0')], [row(0), row(1, generated='bad')],
                     [row(0, gpu_busy_ms='nan'), row(1)]):
            with self.subTest(rows=rows), self.assertRaises(ValueError):
                summarize(rows)

    def test_render_sequence_detects_missing_frame(self):
        self.assertEqual(summarize([row(0, render_sequence='7'), row(1, render_sequence='8')])['intervals'], 1)
        with self.assertRaisesRegex(ValueError, 'Dropped'):
            summarize([row(0, render_sequence='7'), row(1, render_sequence='9')])
        with self.assertRaisesRegex(ValueError, 'missing render sequence'):
            summarize([row(0, render_sequence='7'), row(1, render_sequence='')])

    def test_density_buckets_use_original_adjacent_intervals(self):
        rows = [row(0), row(10, host_draws_between_presents='6499'),
                row(30, host_draws_between_presents='6500'),
                row(60, host_draws_between_presents='8500'),
                row(100, host_draws_between_presents='8501'), row(150)]
        result = density(rows)
        self.assertEqual((result['heavy_samples'], result['ultra_samples'], result['draw_counts_missing']), (2, 1, 1))
        self.assertEqual(result['heavy_p99_ms'], 30)
        self.assertEqual(result['ultra_p99_ms'], 40)
        self.assertEqual(result['heavy_fps'], 40)
        self.assertIsNone(result['heavy_low1_fps'])

    def test_exports_escape_labels_and_keep_missing_values(self):
        metrics = summarize([row(0), row(40)])
        metrics.update(peak_vram_mb=None, peak_over_budget_mb=None, memory_samples=0)
        with tempfile.TemporaryDirectory() as folder:
            target = Path(folder)
            export([{'label': '<script>', 'metrics': metrics}], target)
            document = (target / 'index.html').read_text(encoding='utf-8')
            self.assertIn('&lt;script&gt;', document)
            self.assertIn('Unavailable', document)
            self.assertEqual(json.loads((target / 'results.json').read_text())['status'], 'exploratory')
            with (target / 'results.csv').open(newline='', encoding='utf-8') as stream:
                self.assertEqual(next(csv.reader(stream)), ['run', 'metric', 'value', 'unit'])


if __name__ == '__main__':
    unittest.main()
