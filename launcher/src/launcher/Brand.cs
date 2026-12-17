// Copyright (C) 2026 the Kelvaroq contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
using System.Windows.Media;

namespace OceanBay {
internal static class Brand {
    internal const string Site = "https://github.com/JulioCacko/OceanBay";
    static Geometry Mark(string path) {
        var geometry = Geometry.Parse(path);
        geometry.Freeze();
        return geometry;
    }
}
}
