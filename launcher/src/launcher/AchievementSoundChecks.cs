// Copyright (C) 2026 OceanBay contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.Diagnostics;

namespace OceanBay {
internal static class AchievementSoundChecks {
    internal static void Run(string home) {
        const string key = "OCEANBAY_ACHIEVEMENT_SOUND";
        var preferences = Preferences.Load(home);
        if (preferences.achievementSound.HasValue) throw new InvalidOperationException("Old settings must retain the default sound behavior.");
        var start = new ProcessStartInfo(); start.EnvironmentVariables.Remove(key);
        Product.ConfigureAchievementSound(start,preferences);
        if (start.EnvironmentVariables.ContainsKey(key)) throw new InvalidOperationException("Default must not replace a manual sound setting.");
        start.EnvironmentVariables[key] = "0";
        Product.ConfigureAchievementSound(start,preferences);
        if (start.EnvironmentVariables[key] != "0") throw new InvalidOperationException("Manual mute was lost.");
        foreach (bool enabled in new[]{false,true}) {
            preferences.achievementSound = enabled; preferences.Write(home);
            var loaded = Preferences.Load(home);
            if (loaded.achievementSound != enabled) throw new InvalidOperationException("Sound choice did not persist.");
            Product.ConfigureAchievementSound(start,loaded);
            if (start.EnvironmentVariables[key] != (enabled ? "1" : "0")) throw new InvalidOperationException("Engine did not receive the sound choice.");
        }
        Console.WriteLine("achievementSound: default, manual mute, persisted toggle and engine launch environment OK");
    }
}
}
