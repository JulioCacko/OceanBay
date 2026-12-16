// Copyright (C) 2026 OceanBay contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.IO;

namespace Kelvaroq {
internal static class OceanBaySettingsChecks {
    internal static void Run(string root) {
        string source = Path.Combine(root,"settings.ini"), home = Path.Combine(root,"migrated");
        Directory.CreateDirectory(root);
        string original = "[picture]\nupscaler = fsr\nframe_generation = 2x\nframe_generator = fsr\nmotion_blur = 0\ngamma = 999\nunknown = hi\n";
        File.WriteAllText(source,original);
        Directory.CreateDirectory(home);
        var current = GraphicsSettings.Defaults();
        current.Reflex = "boost"; current.Save(home,"test");
        string old = File.ReadAllText(GraphicsSettings.PathIn(home));
        var entries = OceanBaySettings.Read(source);
        if (entries.Count != 4 || entries.ContainsKey("gamma")) throw new InvalidOperationException("settings import did not validate values");
        string backup = OceanBaySettings.Apply(home,entries);
        var result = GraphicsSettings.Load(home);
        if (backup == null || File.ReadAllText(backup) != old || File.ReadAllText(source) != original ||
            result.Upscaler != "fsr" || result.FrameGeneration != "2x" || result.FrameGenerator != "fsr" ||
            result.Reflex != "boost" || result.TitleChoice("motion_blur",new[]{"off","on"}) != "off")
            throw new InvalidOperationException("settings import changed source or failed to preserve and migrate settings");
        Console.WriteLine("OceanBay settings import: validated values, preserved source and unrelated choices, backed up target.");
    }
}
}
