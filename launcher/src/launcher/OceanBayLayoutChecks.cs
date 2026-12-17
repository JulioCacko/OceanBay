// Copyright (C) 2026 OceanBay contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.Linq;
using System.Windows;

namespace OceanBay {
internal sealed partial class Shell {
    internal static void OceanBayLayoutChecks(string home) {
        UiContext();
        bool saved = Demo.FocusedPreview;
        Demo.FocusedPreview = true;
        Shell shell = null;
        try {
            shell = new Shell(home,new Preferences { onboarded = true, language = "en" },true);
            if (shell.prefs.library.Count != 1 || shell.prefs.library[0].Title != Demo.PreviewTitle)
                throw new InvalidOperationException("The preview must contain one installed-title placeholder.");
            shell.view = new Size(1280,800);
            shell.Draw();
            foreach (int tab in new[]{0,1,2,3,4,5,6,0,2,1}) {
                shell.OceanBayNavigate(tab);
                shell.root.Measure(shell.view); shell.root.Arrange(new Rect(shell.view)); shell.root.UpdateLayout();
                var texts = LogicalTexts(shell.root).ToArray();
                if (shell.oceanTab != tab || texts.Any(t => t.Contains("Exception") || t.Contains("could not be shown")))
                    throw new InvalidOperationException("OceanBay tab failed: " + tab);
                if (shell.oceanTabs.Where((button,index) => button.IsChecked == true && index != tab).Any() ||
                    shell.oceanTabs[tab].IsChecked != true)
                    throw new InvalidOperationException("OceanBay tab selection is out of sync: " + tab);
                if (texts.Any(t => t.Contains("Neon Harbor") || t.Contains("Paper Comets") || t.Contains("59.2")))
                    throw new InvalidOperationException("A preview contains fictional game or benchmark data.");
            }
            if (Demo.ArtFor(Demo.PreviewTitle).Wide != null)
                throw new InvalidOperationException("The public preview must not load installed-title artwork.");
            Console.WriteLine("oceanBayLayout: single-title preview, seven tabs and repeat navigation render without errors");
        } finally {
            if (shell != null) shell.Close();
            Demo.FocusedPreview = saved;
        }
    }
}
}
