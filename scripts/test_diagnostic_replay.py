import json
from pathlib import Path
import tempfile
import unittest

from PIL import Image, ImageDraw

from diagnostic_replay import MARKS, checkpoints, collect, match_runs, publish_local
import test_verify_short_run as fixtures


class ReplayTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.shots = self.root / 'shots'
        self.shots.mkdir()
        self.events = [dict(event='phase', name='flight', qpc_ticks=1000, qpc_hz=1000)]
        self.manifest = dict(format='ocean-bay-bench-shots', version=1, performance_panel=True, shots=[])
        for index, name in enumerate(MARKS, 1):
            hour = 12 if index == 1 else 0
            position = [index, 2, 3]
            self.events.append(dict(event='checkpoint', name=name, qpc_ticks=1000 + index * 15000,
                                    qpc_hz=1000, weather_hash=5, hour=hour, position=position))
            self.manifest['shots'].append(dict(zone=2, hour=hour, checkpoint=name, position=position,
                file=f'zone2-{hour:02d}h-q{index}.jpg', late_ms=40, width=3840, height=2160,
                source=[3840, 2160], **{'pass': 1}))
        self.write()
        self.marks = checkpoints(self.root)

    def write(self):
        (self.root / 'scenario.jsonl').write_text(''.join(json.dumps(e) + '\n' for e in self.events))
        (self.shots / 'shots.json').write_text(json.dumps(self.manifest))

    def test_replay_requires_a_separate_folder_and_matching_metadata(self):
        with self.assertRaisesRegex(ValueError, 'separate'):
            match_runs(self.root, self.root)
        baseline = self.root / 'measurement'
        baseline.mkdir()
        (baseline / 'conditions.json').write_text(json.dumps(dict(purpose='measurement', engine_sha256='a')))
        (self.root / 'conditions.json').write_text(json.dumps(dict(purpose='screenshots', engine_sha256='b',
                                                                  replay_of=str(baseline))))
        with self.assertRaisesRegex(ValueError, 'engine_sha256'):
            match_runs(baseline, self.root)

    def test_checkpoint_order_and_schedule(self):
        self.events[2]['qpc_ticks'] += 1000
        self.write()
        with self.assertRaisesRegex(ValueError, 'schedule'):
            checkpoints(self.root)
        self.events.pop(2)
        self.write()
        with self.assertRaisesRegex(ValueError, 'ordered'):
            checkpoints(self.root)

    def test_wrong_weather_position_or_late_shot_is_rejected(self):
        for change, message in [({'weather_hash': 7}, 'weather'), ({'position': [4, 2, 3]}, 'positions'),
                                ({'elapsed_s': 15.22}, 'route time')]:
            replay = self.marks | {'quarter': self.marks['quarter'] | change}
            with self.subTest(change=change), self.assertRaisesRegex(ValueError, message):
                collect(self.root, self.marks, replay)
        self.manifest['shots'][0]['late_ms'] = 251
        self.write()
        with self.assertRaisesRegex(ValueError, 'missed'):
            collect(self.root, self.marks, self.marks)
        self.manifest['performance_panel'] = False
        self.write()
        with self.assertRaisesRegex(ValueError, 'post-overlay'):
            collect(self.root, self.marks, self.marks)

    def make_pictures(self):
        for i, shot in enumerate(self.manifest['shots']):
            path = self.shots / shot['file']
            with Image.new('RGB', (3840, 2160)) as fixture:
                ImageDraw.Draw(fixture).rectangle((0, 0, 100 * (i+1), 100), fill='white')
                fixture.save(path)
            shot['bytes'] = path.stat().st_size
        self.write()

    def test_full_size_distinct_jpeg_fixtures(self):
        self.make_pictures()
        result = collect(self.root, self.marks, self.marks)
        self.assertEqual([item['route_offset_ms'] for item in result], [40] * 3)
        self.assertEqual(len({item['sha256'] for item in result}), 3)
        first, second, _ = self.manifest['shots']
        (self.shots / second['file']).write_bytes((self.shots / first['file']).read_bytes())
        second['bytes'] = first['bytes']
        self.write()
        with self.assertRaisesRegex(ValueError, 'duplicate'):
            collect(self.root, self.marks, self.marks)

    def test_gallery_exports_only_measurement_timings(self):
        self.make_pictures()
        baseline = self.root / 'measurement'
        baseline.mkdir()
        scenario = [dict(event='pass', name='1', qpc_ticks=1, qpc_hz=1000), *self.events,
                    dict(event='finish', name='flyover', qpc_ticks=61000, qpc_hz=1000)]
        for folder in (baseline, self.root):
            fixture = fixtures.ShortRunValidationTests()
            fixture.setUp()
            self.addCleanup(fixture.tearDown)
            fixture.root = folder
            fixture.write('ending.json', dict(reason='short-route-complete', session_finished=True, source_unchanged=True))
            for name in ('display-before.json', 'display-after.json'):
                fixture.write(name, dict(Width=3840, Height=2160))
            (folder / 'engine.stderr').write_text('small configuration profile off on=false\n')
            fixture.set_render_capture('dlss')
            config = json.loads((folder / 'conditions.json').read_text())
            config.update(engine_sha256='test', reserve='default', gpu=['test'], source_sha256={'test': 'save'},
                          cache_selected_files_sha256={'test': 'cache'})
            if folder != baseline:
                config.update(purpose='screenshots', replay_of=str(baseline))
                (folder / 'engine.stderr').write_text('small configuration profile off on=false\nbenchmark shots: a picture of the output\n')
                # Only the replay contains a hitch.
                csv = folder / 'presents.csv'
                csv.write_text(csv.read_text().replace('1050,1000,', '1001,1000,').replace('1100,1000,', '1149,1000,'))
            fixture.write('conditions.json', config)
            (folder / 'scenario.jsonl').write_text(''.join(json.dumps(e) + '\n' for e in scenario))
        report = self.root / 'report'
        publish_local(baseline, self.root, report)
        run, = json.loads((report / 'results.json').read_text())['runs']
        self.assertEqual(run['metrics']['worst_ms'], 50)
        self.assertEqual(len(run['replay_screenshots']), 3)
        self.assertIn('Screenshot replay', (report / 'index.html').read_text(encoding='utf-8'))
        self.assertEqual(len(list(report.glob('*.jpg'))), 3)


if __name__ == '__main__':
    unittest.main()
