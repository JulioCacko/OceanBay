import json
import tempfile
import unittest
from pathlib import Path

from verify_short_run import verify


class ShortRunValidationTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        self.write('conditions.json', {'profile': 'dlss'})
        self.write('ending.json', {'reason': 'short-route-complete', 'session_finished': True, 'source_unchanged': True})
        self.write('graphics.json', {'texture_detail': 'full', 'frame_generation': 'off', 'upscaler': 'dlss'})
        for f in ('display-before.json', 'display-after.json'):
            self.write(f, {'Width': 3840, 'Height': 2160})
        (self.root / 'engine.stderr').write_text('small configuration profile off on=false\n')
        (self.root / 'presents.csv').write_text('generated\n0\n0\n')
        self.events = [dict(event=e, name=n, console_active='series-x', game_output=[2560, 1440], queued=0, making=0,
                            active_upscaler='dlss', internal=[1920, 1080])
                       for e, n in [('phase', 'flight'), ('checkpoint', 'quarter'), ('checkpoint', 'half'),
                                    ('checkpoint', 'three_quarters'), ('finish', 'flyover')]]
        self.write_events()

    def tearDown(self):
        self.tmp.cleanup()

    def write(self, name, obj):
        (self.root / name).write_text(json.dumps(obj), encoding='utf-8')

    def write_events(self):
        (self.root / 'pipelines.jsonl').write_text(''.join(json.dumps(e) + '\n' for e in self.events), encoding='utf-8')

    def test_valid_checkpoints_are_not_full_verification(self):
        result = verify(self.root)
        self.assertEqual(result['issues'], [])
        self.assertEqual(result['status'], 'checkpoint-evidence-only')

    def test_fallback_and_incorrect_render_are_flagged(self):
        self.events[1]['internal'] = [1280, 720]
        self.write_events()
        (self.root / 'engine.stderr').write_text('small configuration profile off on=false\nsmall configuration profile: streamed textures at step 1\n')
        issues = verify(self.root)['issues']
        self.assertIn('Automatic texture reduction observed', issues)
        self.assertIn('Internal render resolution not confirmed at every checkpoint', issues)

    def test_missing_logs_and_generated_frames_are_flagged(self):
        (self.root / 'engine.stderr').unlink()
        (self.root / 'presents.csv').write_text('generated\n0\n1\n')
        issues = verify(self.root)['issues']
        self.assertIn('Engine log missing', issues)
        self.assertIn('Generated frames observed', issues)

    def test_pipeline_preparation_invalidates_warm_run(self):
        self.events[0]['making'] = 2
        self.write_events()
        self.assertIn('Pipeline preparation was active or unreported at a checkpoint', verify(self.root)['issues'])

    def test_requested_guard_requires_evidence_from_the_running_engine(self):
        self.write('conditions.json', {'profile': 'dlss', 'standby': 'guard'})
        self.assertIn('Standby evidence missing or invalid', verify(self.root)['issues'])
        self.write('bench-plan.json', {'passes': [{'zone': 2, 'warmup': False}]})
        events = [('pass', '1', 1), ('phase', 'flight', 1000), ('finish', 'flyover', 61000)]
        (self.root / 'scenario.jsonl').write_text(''.join(
            json.dumps(dict(event=e, name=n, qpc_ticks=t, qpc_hz=1000)) + '\n' for e, n, t in events))
        (self.root / 'memory.csv').write_text('qpc_ticks,qpc_hz,card_used_mb,card_budget_mb,standby_mode\n1001,1000,5,10,Off\n')
        self.assertIn('Standby mode does not match the requested policy', verify(self.root)['issues'])

    def test_render_change_invalidates_a_matching_checkpoint(self):
        self.events[3]['render_moved'] = True
        self.write_events()
        self.assertIn('Render size changed or a frame generator was active', verify(self.root)['issues'])

    def set_render_capture(self, profile):
        native = profile == 'native'
        with (self.root / 'engine.stderr').open('a') as log:
            log.write('benchmark shots: none taken (OCEANBAY_BENCH_SHOTS=0)\n')
        self.write('conditions.json', {'profile': profile, 'detail': 'full', 'render_evidence': 'frame-setup-v1',
                                       'standby': 'off', 'purpose': 'measurement',
                                       'native_title_sizes': '1' if native else '0'})
        (self.root / 'memory.csv').write_text(
            'qpc_ticks,qpc_hz,card_used_mb,card_budget_mb,standby_mode\n'
            + ''.join(f'{i*1000},1000,6000,6640,Off\n' for i in range(1, 61)))
        self.write('graphics.json', {'texture_detail': 'full', 'frame_generation': 'off',
                                     'upscaler': 'off' if native else 'dlss', 'render_scale': 100 if native else 75,
                                     'title_settings': {'scaling_mode': '1/1', 'resolution': '2560x1440'}})
        self.write('bench-plan.json', {'passes': [{'zone': 2, 'warmup': False}]})
        events = [('pass', '1', 1), ('phase', 'flight', 1000), ('finish', 'flyover', 61000)]
        (self.root / 'scenario.jsonl').write_text(''.join(
            json.dumps(dict(event=e, name=n, qpc_ticks=t, qpc_hz=1000)) + '\n' for e, n, t in events))
        for event in self.events:
            event.update(active_upscaler='off' if native else 'dlss', internal=[2560, 1440] if native else [1920, 1080],
                         internal_source='title-frame-setup' if native else 'upscale-dispatch')
        self.write_events()
        (self.root / 'presents.csv').write_text(
            'qpc_ticks,qpc_hz,swap_chain,generated,dlss_evaluated_total,upscale_failed_total,upscale_recovered_total,render_sequence\n'
            + ''.join(f'{1000 + 50*i},1000,1,0,{0 if native else i},0,0,{i+1}\n' for i in range(1200)))

    def test_partial_capture_is_inconclusive(self):
        self.set_render_capture('native')
        path = self.root / 'presents.csv'
        path.write_text(''.join(path.read_text().splitlines(True)[:-100]))
        self.assertIn('Incomplete presentation coverage for the 60-second flight', verify(self.root)['issues'])

    def test_omitted_memory_samples_are_inconclusive(self):
        self.set_render_capture('dlss')
        path = self.root / 'memory.csv'
        lines = path.read_text().splitlines(True)
        path.write_text(''.join(lines[:24] + lines[26:]))
        self.assertIn('Memory samples leave a gap over two seconds', verify(self.root)['issues'])

    def test_shots_invalidate_timing_even_when_capture_also_logged_as_disabled(self):
        self.set_render_capture('dlss')
        with (self.root / 'engine.stderr').open('a') as log:
            log.write('benchmark shots: a picture of the output\n')
        self.assertIn('Capture was enabled during measurement', verify(self.root)['issues'])

    def test_legacy_capture_is_flagged_by_manifest_alone(self):
        (self.root / 'shots').mkdir()
        self.write('shots/shots.json', {'shots': []})
        self.assertIn('Screenshot capture cannot be included in a timing run', verify(self.root)['issues'])

    def test_native_size_needs_title_observation(self):
        self.set_render_capture('native')
        self.assertEqual(verify(self.root)['issues'], [])
        self.events[1].pop('internal_source')
        self.write_events()
        self.assertIn('Internal render dimensions lack a matching measurement source', verify(self.root)['issues'])

    def test_fallback_invalidates_an_otherwise_matching_dlss_capture(self):
        self.set_render_capture('dlss')
        self.assertEqual(verify(self.root)['issues'], [])
        path = self.root / 'presents.csv'
        path.write_text(path.read_text().replace(',1199,0,0,1200', ',1199,1,1,1200'))
        self.assertIn('Upscaler failed or fell back to native color during the flight', verify(self.root)['issues'])


if __name__ == '__main__':
    unittest.main()
