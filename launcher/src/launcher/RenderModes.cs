// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.Diagnostics;
using System.IO;
using System.Linq;

namespace OceanBay {
internal static class RenderModes {
    internal const string Variable = "OCEANBAY_RENDER_BACKEND";
    internal static readonly string[] Choices = {"d3d12","vulkan"};
    internal static string Folder(string native) { return Path.Combine(native,"renderers","vulkan"); }
    internal static bool Available(string native) {
        string folder = Folder(native);
        return new[]{"oceanbay-engine.exe","d3d12.dll","d3d12core.dll","dxgi.dll","d3d11.dll","dxvk.conf","runtime.json"}
            .All(name => File.Exists(Path.Combine(folder,name)))
            && Directory.Exists(Path.Combine(folder,"shader-replace"));
    }
    internal static string Cache(string cache) {
        string suffix = Path.Combine("renderers","vulkan");
        return cache.TrimEnd(Path.DirectorySeparatorChar).EndsWith(suffix,StringComparison.OrdinalIgnoreCase)
            ? cache : Path.Combine(cache,suffix);
    }
    internal static void Apply(ProcessStartInfo start,string mode,string native) {
        mode = mode ?? "d3d12";
        if (!Choices.Contains(mode)) throw new Problem("badSettings");
        start.EnvironmentVariables[Variable] = mode;
        if (mode != "vulkan") return;
        if (!Available(native)) throw new Problem("vulkanMissing");
        start.EnvironmentVariables["DXVK_CONFIG_FILE"] = Path.Combine(Folder(native),"dxvk.conf");
        start.EnvironmentVariables["OCEANBAY_VULKAN_NVAPI"] = File.Exists(Path.Combine(Folder(native),"nvapi64.dll")) ? "1" : "0";
        if (String.Equals(Path.GetFileName(start.FileName),"oceanbay-engine.exe",StringComparison.OrdinalIgnoreCase)) {
            start.FileName = Path.Combine(Folder(native),"oceanbay-engine.exe");
            start.WorkingDirectory = Folder(native);
        }
        string cache = start.EnvironmentVariables["OCEANBAY_CACHE_DIR"];
        if (!String.IsNullOrEmpty(cache)) {
            cache = Cache(cache);
            Directory.CreateDirectory(cache);
            start.EnvironmentVariables["OCEANBAY_CACHE_DIR"] = cache;
            start.EnvironmentVariables["VKD3D_SHADER_CACHE_PATH"] = cache;
        }
    }
}
}
