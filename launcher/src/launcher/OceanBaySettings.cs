// Copyright (C) 2026 OceanBay contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;

namespace OceanBay {
internal static class OceanBaySettings {
    internal static Dictionary<string,string> Read(string path) {
        Files.NoLinks(path);
        var info = new FileInfo(path);
        if (!info.Exists || info.Length > 1024 * 1024) throw new IOException("Settings file missing or larger than 1 MiB.");
        var entries = new Dictionary<string,string>(StringComparer.OrdinalIgnoreCase);
        foreach (string line in File.ReadAllLines(path)) {
            string text = line.Trim().TrimStart('\uFEFF');
            if (text.Length == 0 || text.StartsWith(";") || text.StartsWith("#") || text.StartsWith("[")) continue;
            int equals = text.IndexOf('=');
            if (equals <= 0) continue;
            string key = text.Substring(0,equals).Trim();
            string raw = text.Substring(equals + 1).Split(';','#')[0].Trim();
            var option = GameMenu.Find(key);
            string value = option == null ? null : GameMenu.Imposed(option,raw);
            if (value == null) entries.Remove(key); else entries[key] = value;
        }
        return entries;
    }

    internal static string Apply(string home,Dictionary<string,string> entries) {
        if (entries == null || entries.Count == 0) return null;
        Directory.CreateDirectory(home);
        Files.NoLinks(home,true);
        string path = GraphicsSettings.PathIn(home);
        var settings = GraphicsSettings.Load(home);
        if (settings.Corrupt || settings.ReadOnly) throw new IOException("Existing graphics settings are unreadable or from a newer version.");
        string backup = null;
        if (File.Exists(path)) {
            Files.NoLinks(path);
            backup = path + ".before-oceanbay-import-" + Guid.NewGuid().ToString("N");
            File.Copy(path,backup,false);
        }
        foreach (var entry in entries.OrderBy(x => x.Key == "frame_generator" ? 1 : 0))
            GameMenu.Choose(settings,GameMenu.Find(entry.Key),entry.Value);
        settings.Save(home,"launcher");
        return backup;
    }
}
}
