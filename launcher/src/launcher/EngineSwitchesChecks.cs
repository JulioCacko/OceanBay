// Copyright (C) 2026 the Kelvaroq contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;

namespace OceanBay {
internal static class EngineSwitchesChecks {
    static void Need(bool condition,string detail) {
        if (!condition) throw new InvalidOperationException("engineSwitches: " + detail);
    }
    static ProcessStartInfo Start() {
        var start = new ProcessStartInfo("cmd.exe") { UseShellExecute = false };
        foreach (string key in start.EnvironmentVariables.Keys.Cast<string>().ToList())
            if (key.StartsWith("OCEANBAY_",StringComparison.OrdinalIgnoreCase)) start.EnvironmentVariables.Remove(key);
        return start;
    }
    internal static void Run(string root) {
        foreach (var console in new[]{null,"series-x","series-s"}) {
            var child = Start();
            child.EnvironmentVariables["OCEANBAY_TEXTURE_DETAIL"] = "full";
            EngineSwitches.PreserveTextureDetail(child,console);
            Need(child.EnvironmentVariables["OCEANBAY_SMALL_PROFILE"] == (console == "series-s" ? null : "0"),
                "Series X keeps the selected texture detail");
            Need(child.EnvironmentVariables["OCEANBAY_TEXTURE_DETAIL"] == "full","texture selection unchanged");
            child.EnvironmentVariables["OCEANBAY_SMALL_PROFILE"] = "1";
            EngineSwitches.PreserveTextureDetail(child,console);
            Need(child.EnvironmentVariables["OCEANBAY_SMALL_PROFILE"] == "1","manual override retained");
        }
        var refused = new List<string>();
        var names = EngineSwitches.Parse("OCEANBAY_TERRAIN_EXECZ=0\r\nOCEANBAY_LONGSESSION_FIX=0\n\nOCEANBAY_TERRAIN_EXECZ=0\n" +
            "OCEANBAY_DLSS_MOTION_LIGHTING=1\nOCEANBAY_VRAM_AUTO_HEADROOM = 0\n\"OCEANBAY_DLSS_CONTINUOUS_HISTORY=0\"\noceanbay_shader_gate=0\n" +
            "OTHER_SWITCH=0\nOCEANBAY_SHADER_GATE=0 # off\n OCEANBAY_SMALL_PROFILE=0\nOCEANBAY_X=",refused);
        Need(names.SequenceEqual(new[]{"OCEANBAY_TERRAIN_EXECZ","OCEANBAY_LONGSESSION_FIX"}),"accepted " + String.Join(",",names));
        Need(refused.Count == 8,"set aside " + refused.Count);
        Need(EngineSwitches.Parse("",null).Count == 0 && EngineSwitches.Parse(null,null).Count == 0,"empty");

        string dir = Path.Combine(root,"engine-switches");
        Directory.CreateDirectory(dir);
        try {
            var start = Start();
            Need(EngineSwitches.Apply(start,dir,new List<string>()).Count == 0,"absent file");
            File.WriteAllText(EngineSwitches.PathIn(dir),"OCEANBAY_TERRAIN_EXECZ=0\nOCEANBAY_LONGSESSION_FIX=0\nOCEANBAY_DLSS_MOTION_LIGHTING=1\n");
            start = Start();
            start.EnvironmentVariables["OCEANBAY_LONGSESSION_FIX"] = "1";
            var set = EngineSwitches.Apply(start,dir,new List<string>());
            Need(set.SequenceEqual(new[]{"OCEANBAY_TERRAIN_EXECZ"}),"set " + String.Join(",",set));
            Need(start.EnvironmentVariables["OCEANBAY_TERRAIN_EXECZ"] == "0","off");
            Need(start.EnvironmentVariables["OCEANBAY_LONGSESSION_FIX"] == "1","player first");
            Need(String.IsNullOrEmpty(start.EnvironmentVariables["OCEANBAY_DLSS_MOTION_LIGHTING"]),"never on");
            File.WriteAllText(EngineSwitches.PathIn(dir),"OCEANBAY_DIRECT_BINDINGS=0\nOCEANBAY_SEND_EARLY=0\n");
            var game = Start();
            EngineSwitches.ForGame(game,dir);
            var preparation = Start();
            Precompile.PreparationSwitches(preparation,dir);
            Need(preparation.EnvironmentVariables["OCEANBAY_DIRECT_BINDINGS"] == "0" && preparation.EnvironmentVariables["OCEANBAY_SEND_EARLY"] == "0",
                "the preparation takes the file");
            Need(new[]{"OCEANBAY_DIRECT_BINDINGS","OCEANBAY_SEND_EARLY"}.All(k => preparation.EnvironmentVariables[k] == game.EnvironmentVariables[k]),
                "the preparation as the game");
            string saved = Environment.GetEnvironmentVariable("OCEANBAY_LAUNCHER_MINIMIZE");
            try {
                File.WriteAllText(EngineSwitches.PathIn(dir),"OCEANBAY_LAUNCHER_MINIMIZE=0\n");
                Environment.SetEnvironmentVariable("OCEANBAY_LAUNCHER_MINIMIZE",null);
                Need(EngineSwitches.OffForLauncher("OCEANBAY_LAUNCHER_MINIMIZE",dir),"launcher switch off from the file");
                Environment.SetEnvironmentVariable("OCEANBAY_LAUNCHER_MINIMIZE","1");
                Need(!EngineSwitches.OffForLauncher("OCEANBAY_LAUNCHER_MINIMIZE",dir),"launcher switch: the environment first");
                Environment.SetEnvironmentVariable("OCEANBAY_LAUNCHER_MINIMIZE",null);
                Need(!EngineSwitches.OffForLauncher("OCEANBAY_SHADER_GATE",dir),"launcher switch: only the names the file holds");
            } finally { Environment.SetEnvironmentVariable("OCEANBAY_LAUNCHER_MINIMIZE",saved); }
            File.Delete(EngineSwitches.PathIn(dir));
            Directory.CreateDirectory(EngineSwitches.PathIn(dir));
            start = Start();
            Need(EngineSwitches.Apply(start,dir,new List<string>()).Count == 0,"unreadable file");
        } finally {
            try { Directory.Delete(dir,true); } catch (IOException) { } catch (UnauthorizedAccessException) { }
        }
        Need(Product.EngineSwitchesForGames,"wired into the games' start");
        Console.WriteLine("engineSwitches: off only, player first, absent or unreadable ignored, games and preparation, launcher minimize");
    }
}
}
