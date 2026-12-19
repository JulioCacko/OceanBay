// Copyright (C) 2026 OceanBay contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using System.Windows.Media.Imaging;

namespace OceanBay {
internal sealed partial class Shell {
    sealed class AchievementEntry {
        internal string Id, Name, Description, Score;
        internal BitmapSource Picture;
    }
    static AchievementEntry[] achievementEntries;
    static AchievementEntry[] AchievementEntries() {
        if (achievementEntries != null) return achievementEntries;
        var assembly = Assembly.GetExecutingAssembly();
        string[] lines;
        using (var reader = new StreamReader(assembly.GetManifestResourceStream("achievements.txt")))
            lines = reader.ReadToEnd().Split(new[]{'\r','\n'},StringSplitOptions.RemoveEmptyEntries);
        byte[] pixels;
        using (var stream = assembly.GetManifestResourceStream("icons.rgb"))
        using (var output = new MemoryStream()) { stream.CopyTo(output); pixels = output.ToArray(); }
        if (pixels.Length != lines.Length * 64 * 64 * 3) throw new InvalidDataException("Achievement picture count mismatch.");
        achievementEntries = lines.Select((line,index) => {
            var fields = line.Split('\t');
            if (fields.Length != 5) throw new InvalidDataException("Invalid achievement catalog.");
            var picture = new byte[64 * 64 * 3]; Array.Copy(pixels,index * picture.Length,picture,0,picture.Length);
            var bitmap = BitmapSource.Create(64,64,96,96,PixelFormats.Rgb24,null,picture,64 * 3); bitmap.Freeze();
            return new AchievementEntry { Id = fields[0], Name = fields[1], Description = fields[2], Score = fields[4], Picture = bitmap };
        }).ToArray();
        return achievementEntries;
    }

    internal static void AchievementGalleryChecks(string home) {
        UiContext(); bool previous = Demo.FocusedPreview; Demo.FocusedPreview = true;
        Shell shell = null;
        try {
            shell = new Shell(home,new Preferences { onboarded = true, language = "en" },true);
            shell.current = shell.prefs.library[0];
            var entries = AchievementEntries();
            if (entries.Length != 55 || entries.Any(e => e.Picture == null || !e.Score.EndsWith("G")) ||
                entries.Sum(e => Int32.Parse(e.Score.TrimEnd('G'),CultureInfo.InvariantCulture)) != 1000)
                throw new InvalidDataException("Incomplete gallery assets.");
            string fixture = Path.Combine(home,"gallery-progress.txt");
            File.WriteAllText(fixture,"1\t100\t1700000000\nfixtureOther\t45\t0\n");
            byte[] original = File.ReadAllBytes(fixture);
            var progress = ReadAchievementProgress(fixture);
            if (progress["1"].Item2 != 1700000000L || progress["fixtureOther"].Item1 != 45 ||
                !original.SequenceEqual(File.ReadAllBytes(fixture)))
                throw new InvalidDataException("Gallery must preserve recorded progress and timestamps.");
            foreach (string invalid in new[]{ "1\t101\t0\n", "1\t40\t1700000000\n", "1\t100\t1\n1\t100\t1\n", "bad-id\t40\t0\n" }) {
                File.WriteAllText(fixture,invalid);
                bool refused = false;
                try { ReadAchievementProgress(fixture); } catch (InvalidDataException) { refused = true; }
                if (!refused || File.ReadAllText(fixture) != invalid)
                    throw new InvalidDataException("Invalid progress must be refused without rewriting it.");
            }
            shell.achievementGallery = true; shell.view = new Size(1280,800); shell.Draw();
            shell.root.Measure(shell.view); shell.root.Arrange(new Rect(shell.view)); shell.root.UpdateLayout();
            if (!LogicalTexts(shell.root).Contains(shell.T("achievementMappingWarning")) ||
                !entries.Take(54).Select(e => e.Id).SequenceEqual(Enumerable.Range(1,54).Select(i => i.ToString(CultureInfo.InvariantCulture))) ||
                entries[54].Id != "-" || entries[54].Score != "0G" ||
                entries[0].Name != "Just Like Paradise" || !entries[42].Name.StartsWith("In The Beginning",StringComparison.Ordinal))
                throw new InvalidDataException("Incorrect service IDs or platinum separation.");
            var dates = Enumerable.Range(1,7).ToDictionary(i => i.ToString(CultureInfo.InvariantCulture),i => Tuple.Create(i == 7 ? 40 : 100,(long)i));
            if (!RecentUnlocks(entries,dates).Select(e => e.Id).SequenceEqual(new[]{"6","5","4","3","2"}))
                throw new InvalidDataException("Recent unlocks must use the five latest recorded timestamps.");
            string output = Environment.GetEnvironmentVariable("OCEANBAY_TEST_SCREENSHOTS");
            if (!String.IsNullOrEmpty(output)) {
                Directory.CreateDirectory(output);
                var bitmap = new RenderTargetBitmap(1280,800,96,96,PixelFormats.Pbgra32); bitmap.Render(shell.root);
                var png = new PngBitmapEncoder(); png.Frames.Add(BitmapFrame.Create(bitmap));
                using (var file = File.Create(Path.Combine(output,"achievement-gallery.png"))) png.Save(file);
            }
            foreach (string code in Locale.Codes) {
                shell.locale = new Locale(code,code);
                foreach (var size in new[]{ new Size(1280,720), new Size(2560,1080) }) {
                    shell.view = size; shell.Draw();
                    shell.root.Measure(size); shell.root.Arrange(new Rect(size)); shell.root.UpdateLayout();
                    if (!LogicalTexts(shell.root).Contains(shell.T("achievementMappingWarning")))
                        throw new InvalidDataException("Missing mapping warning for " + code);
                }
            }
            shell.OceanBayNavigate(1);
            if (shell.achievementGallery) throw new InvalidDataException("Gallery must close when a game tab opens.");
            Console.WriteLine("achievementGallery: 55 pictures, names, descriptions and available gamerscore; 54 service IDs and separate platinum; no progress written");
        } finally { if (shell != null) shell.Close(); Demo.FocusedPreview = previous; }
    }
    static Dictionary<string,Tuple<int,long>> ReadAchievementProgress(string path) {
        var progress = new Dictionary<string,Tuple<int,long>>(StringComparer.Ordinal);
        if (File.Exists(path)) {
            Files.NoLinks(path);
            if (new FileInfo(path).Length > 65536) throw new InvalidDataException("Achievement progress exceeds its size limit.");
            foreach (string line in File.ReadAllLines(path)) {
                var f = line.Split('\t'); int percent; long stamp;
                if (f.Length != 3 || f[0].Length < 1 || f[0].Length > 64 ||
                    f[0].Any(c => !(c >= '0' && c <= '9' || c >= 'a' && c <= 'z' || c >= 'A' && c <= 'Z')) ||
                    !Int32.TryParse(f[1],out percent) || percent < 0 || percent > 100 ||
                    !Int64.TryParse(f[2],out stamp) || stamp < 0 || stamp > 253402300799 ||
                    (percent < 100 && stamp != 0) || progress.ContainsKey(f[0]))
                    throw new InvalidDataException("Invalid achievement progress; original file preserved.");
                progress.Add(f[0],Tuple.Create(percent,stamp));
            }
        }
        return progress;
    }

    static IEnumerable<AchievementEntry> RecentUnlocks(AchievementEntry[] entries, Dictionary<string,Tuple<int,long>> progress) {
        return entries.Where(e => e.Id != "-" && progress.ContainsKey(e.Id) &&
                progress[e.Id].Item1 == 100 && progress[e.Id].Item2 > 0)
            .OrderByDescending(e => progress[e.Id].Item2).Take(5);
    }

    FrameworkElement AchievementGallery() {
        var panel = new StackPanel { Margin = new Thickness(30,8,30,28) };
        var back = Btn(T("back"),delegate { achievementGallery = false; RenderPage(false); },"Ghost",Icons.Of("arrow-left"));
        back.HorizontalAlignment = HorizontalAlignment.Left; panel.Children.Add(back);
        back.Loaded += delegate { back.Focus(); };
        panel.Children.Add(Heading(T("achievements"),28,P("Ink")));
        var progress = demo ? new Dictionary<string,Tuple<int,long>>(StringComparer.Ordinal) :
            ReadAchievementProgress(Path.Combine(prefs.ActiveData,"7952987A","achievements.txt"));
        var entries = AchievementEntries();
        var tracked = entries.Where(e => e.Id != "-").ToArray();
        var earned = tracked.Where(e => progress.ContainsKey(e.Id) && progress[e.Id].Item1 == 100).ToArray();
        int points = earned.Sum(e => Int32.Parse(e.Score.TrimEnd('G'),CultureInfo.InvariantCulture));
        var summary = Text(T("achievementSummary",earned.Length.ToString(),tracked.Length.ToString()) + "  ·  " + points + " / 1000G",14,P("Muted"));
        summary.Margin = new Thickness(0,8,0,12); panel.Children.Add(summary);
        var recent = RecentUnlocks(entries,progress).ToArray();
        if (recent.Length > 0) {
            var latest = Card(panel,T("achievementRecent"),null);
            foreach (var item in recent)
                latest.Children.Add(Text(item.Name + "  ·  " + item.Score,14,P("Ink")));
        }
        var warning = Text(T("achievementMappingWarning"),13,P("Muted")); warning.TextWrapping = TextWrapping.Wrap;
        warning.Margin = new Thickness(0,0,0,18); panel.Children.Add(warning);
        foreach (var entry in entries) {
            Tuple<int,long> state; bool mapped = entry.Id != "-";
            bool recorded = mapped && progress.TryGetValue(entry.Id,out state);
            state = mapped && progress.ContainsKey(entry.Id) ? progress[entry.Id] : Tuple.Create(0,0L);
            var card = Card(panel,entry.Name,null);
            var row = new DockPanel();
            var image = new Image { Source = entry.Picture, Width = 64, Height = 64, Margin = new Thickness(0,0,18,0) };
            DockPanel.SetDock(image,Dock.Left); row.Children.Add(image);
            var details = new StackPanel();
            var description = Text(entry.Description,14,P("Ink")); description.TextWrapping = TextWrapping.Wrap; details.Children.Add(description);
            details.Children.Add(Text(String.IsNullOrEmpty(entry.Score) ? T("achievementScoreUnknown") : entry.Score,13,P("AccentLine")));
            string status = !mapped ? T("achievementPlatinum") : !recorded ? T("achievementNotRecorded") : state.Item1 + "%";
            if (state.Item2 > 0) status += " · " + DateTimeOffset.FromUnixTimeSeconds(state.Item2).ToLocalTime().ToString("g",CultureInfo.CurrentCulture);
            details.Children.Add(Text(status,12,P("Muted"))); row.Children.Add(details); card.Children.Add(row);
        }
        foreach (var saved in progress.Where(p => !entries.Any(e => e.Id == p.Key)).OrderBy(p => p.Key,StringComparer.Ordinal)) {
            var card = Card(panel,T("achievementUnmapped") + " · " + saved.Key,null);
            string status = saved.Value.Item1 + "%";
            if (saved.Value.Item2 > 0)
                status += " · " + DateTimeOffset.FromUnixTimeSeconds(saved.Value.Item2).ToLocalTime().ToString("g",locale.Culture);
            card.Children.Add(Text(status,14,P("Ink")));
            card.Children.Add(Text(T("achievementScoreUnknown"),12,P("Muted")));
        }
        return Scroll(panel);
    }
}
}
