// Copyright (C) 2026 OceanBay contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;

namespace OceanBay {
internal sealed class ProfileDiscovery {
    internal string Folder;
    internal DateTime Latest;

    static IEnumerable<string> Children(string root) {
        if (String.IsNullOrWhiteSpace(root) || !Directory.Exists(root)) return new string[0];
        try {
            Files.NoLinks(root);
            return Directory.GetDirectories(root);
        } catch (Exception ex) {
            if (!(ex is Problem || ex is IOException || ex is UnauthorizedAccessException)) throw;
            return new string[0];
        }
    }

    internal static IEnumerable<string> Roots(string local,string app,string game) {
        // Identify older installations by their title layout, including renamed folders.
        var parents = new HashSet<string>(Files.Names) { local };
        foreach (var path in new[]{app,game}) {
            if (String.IsNullOrWhiteSpace(path)) continue;
            var parent = Directory.GetParent(Files.Full(path));
            if (parent != null && parent.Parent != null) parents.Add(parent.FullName);
        }
        foreach (var parent in parents) foreach (var install in Children(parent)) {
            yield return Path.Combine(install,"data");
            yield return Path.Combine(install,"PlayerData","Local","OceanBay","data");
            foreach (var profile in Children(Path.Combine(install,"profiles")))
                yield return Path.Combine(profile,"data");
        }
    }

    internal static List<ProfileDiscovery> Find(IEnumerable<string> roots,string active,string titleId) {
        var matches = new List<ProfileDiscovery>();
        var seen = new HashSet<string>(Files.Names);
        foreach (string data in roots) {
            string title = Path.Combine(data,titleId);
            if (!seen.Add(title) || !Directory.Exists(Path.Combine(title,"saves"))) continue;
            try {
                if (Files.Overlap(data,active)) continue;
                Files.NoLinks(Path.Combine(title,"saves"));
                var slots = SaveFiles.Scan(Path.Combine(title,"saves"),true,false);
                if (slots.Count == 0 || slots.Any(s => s.Damaged || !Files.Names.Equals(s.Title,titleId))) continue;
                matches.Add(new ProfileDiscovery { Folder = title, Latest = slots.Max(s => s.Time) });
            } catch (Exception ex) {
                if (!(ex is Problem || ex is IOException || ex is UnauthorizedAccessException || ex is InvalidDataException)) throw;
            }
        }
        return matches.OrderByDescending(x => x.Latest).ToList();
    }
}
}
