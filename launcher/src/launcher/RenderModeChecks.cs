// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.Diagnostics;
using System.IO;

namespace OceanBay {
internal static class RenderModeChecks {
    internal static void Run(string root) {
        Action<bool,string> need = (ok,why) => { if (!ok) throw new InvalidOperationException("renderModes: " + why); };
        string native = Path.Combine(root,"native");
        Directory.CreateDirectory(native);
        var direct = new ProcessStartInfo(Path.Combine(native,"oceanbay-engine.exe"));
        direct.EnvironmentVariables["OCEANBAY_CACHE_DIR"] = Path.Combine(root,"cache","series-x");
        string cache = direct.EnvironmentVariables["OCEANBAY_CACHE_DIR"];
        RenderModes.Apply(direct,null,native);
        need(direct.EnvironmentVariables[RenderModes.Variable] == "d3d12" && direct.EnvironmentVariables["OCEANBAY_CACHE_DIR"] == cache,"native default and cache unchanged");
        need(!RenderModes.Available(native),"missing runtime unavailable");
        bool refused = false;
        try { RenderModes.Apply(direct,"vulkan",native); } catch (Problem) { refused = true; }
        need(refused,"missing Vulkan must not launch native mode");
        string folder = RenderModes.Folder(native);
        Directory.CreateDirectory(Path.Combine(folder,"shader-replace"));
        foreach (string name in new[]{"oceanbay-engine.exe","d3d12.dll","d3d12core.dll","dxgi.dll","d3d11.dll","dxvk.conf","runtime.json"}) File.WriteAllText(Path.Combine(folder,name),"fixture");
        File.Delete(Path.Combine(folder,"d3d11.dll"));
        need(!RenderModes.Available(native),"reject a runtime that would mix native D3D11 and DXVK DXGI");
        File.WriteAllText(Path.Combine(folder,"d3d11.dll"),"fixture");
        RenderModes.Apply(direct,"vulkan",native);
        need(direct.FileName == Path.Combine(folder,"oceanbay-engine.exe") && direct.WorkingDirectory == folder,"preparation uses isolated native process");
        need(direct.EnvironmentVariables["OCEANBAY_CACHE_DIR"] == RenderModes.Cache(cache),"separate Vulkan cache");
        need(direct.EnvironmentVariables["DXVK_CONFIG_FILE"] == Path.Combine(folder,"dxvk.conf"),"select the real-adapter configuration explicitly");
        need(direct.EnvironmentVariables["OCEANBAY_VULKAN_NVAPI"] == "0","no bridge without its payload");
        File.WriteAllText(Path.Combine(folder,"nvapi64.dll"),"fixture");
        need(direct.EnvironmentVariables["VKD3D_SHADER_CACHE_PATH"] == RenderModes.Cache(cache),"vkd3d cache variable names a directory");
        need(Directory.Exists(RenderModes.Cache(cache)),"cache exists before the preparation device starts");
        RenderModes.Apply(direct,"vulkan",native);
        need(direct.EnvironmentVariables["OCEANBAY_CACHE_DIR"] == RenderModes.Cache(cache),"cache suffix applied once");
        need(direct.EnvironmentVariables["OCEANBAY_VULKAN_NVAPI"] == "1","preload the packaged bridge before the device starts");
        var cli = new ProcessStartInfo(Path.Combine(root,"oceanbay-cli.exe"));
        RenderModes.Apply(cli,"vulkan",native);
        need(Path.GetFileName(cli.FileName) == "oceanbay-cli.exe" && cli.EnvironmentVariables[RenderModes.Variable] == "vulkan","keep CLI worker for journal and lifecycle");
        var preferences = new Preferences();
        preferences.renderBackend = "vulkan";
        need(Files.Json.Deserialize<Preferences>(preferences.Snapshot()).renderBackend == "vulkan","preference survives serialization");
        foreach (string language in Locale.Codes) {
            var locale = new Locale(language);
            foreach (string key in new[]{"renderBackend","renderBackendHelp","vulkanExperimental","vulkanMissing"})
                need(locale.T(key) != key,"localized " + language + ": " + key);
        }
        Console.WriteLine("renderModes: native default, missing-runtime refusal, preparation/CLI routing, cache isolation, preference and nine languages");
    }
}
}
