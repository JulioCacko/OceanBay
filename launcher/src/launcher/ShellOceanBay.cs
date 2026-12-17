// Copyright (C) 2026 OceanBay contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.Collections.Generic;
using System.Linq;
using System.Windows;
using System.Windows.Automation;
using System.Windows.Controls;
using System.Windows.Media;

namespace OceanBay {
internal sealed partial class Shell {
    int oceanTab;
    bool achievementGallery;
    Border oceanPlayHost;
    readonly List<RadioButton> oceanTabs = new List<RadioButton>();
    bool oceanSelecting;
    bool OceanBayLayout {
        get { return Demo.FocusedPreview || (!demo && prefs.library.Count == 1 &&
            String.Equals(System.IO.Path.GetFileName(prefs.library[0].path),"game_scarlett_master.exe",StringComparison.OrdinalIgnoreCase)); }
    }
    void BuildOceanBayLayout() {
        current = prefs.library[0];
        if (page == "library") page = "details";
        var hiddenRail = (FrameworkElement)Rail();
        hiddenRail.Visibility = Visibility.Collapsed;
        layout.Children.Add(hiddenRail);
        layout.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        layout.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        layout.RowDefinitions.Add(new RowDefinition());
        layout.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        var header = new DockPanel { Margin = new Thickness(30,20,30,16), LastChildFill = false };
        var identity = new StackPanel { Orientation = Orientation.Horizontal };
        identity.Children.Add(Theme.Logo(46,P("Accent")));
        var words = new StackPanel { Margin = new Thickness(14,0,0,0) };
        words.Children.Add(Heading("OCEANBAY",28,P("Ink")));
        words.Children.Add(Text(Demo.PreviewTitle + "  ·  " + Product.Version,13,P("Muted")));
        identity.Children.Add(words); header.Children.Add(identity);
        var options = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };
        DockPanel.SetDock(options,Dock.Right);
        options.Children.Add(Btn(T("warmup"),delegate { Go("warmup"); },"Button",Icons.Of("sparkles")));
        var about = Btn(T("about"),delegate { section = "about"; oceanTab = 6; if (page == "settings") RenderPage(false); else Go("settings"); },"Button",Icons.Of("info"));
        about.Margin = new Thickness(10,0,0,0); options.Children.Add(about); header.Children.Add(options);
        layout.Children.Add(header);
        var tabs = new WrapPanel { Margin = new Thickness(30,0,30,14) };
        oceanTabs.Clear();
        for (int i = 0; i < 7; i++) {
            int tab = i;
            var button = new RadioButton { Style = S("Segment"), GroupName = "oceanbay-tabs",
                Content = T("oceanTab" + i), IsChecked = (page == "settings" ? 6 : oceanTab) == i,
                Padding = new Thickness(18,10,18,10), MinWidth = 100, Margin = new Thickness(0,0,6,4) };
            AutomationProperties.SetName(button,T("oceanTab" + i));
            button.Checked += delegate {
                if (!button.IsLoaded || oceanSelecting) return;
                OceanBayNavigate(tab);
            };
            tabs.Children.Add(button);
            oceanTabs.Add(button);
        }
        Grid.SetRow(tabs,1); layout.Children.Add(tabs);
        stage = new Grid(); Grid.SetRow(stage,2); layout.Children.Add(stage);
        var footer = new DockPanel { Margin = new Thickness(30,14,30,20), LastChildFill = true };
        oceanPlayHost = new Border { Child = PlayButton(current,true), Width = 240, HorizontalAlignment = HorizontalAlignment.Right };
        DockPanel.SetDock(oceanPlayHost,Dock.Right); footer.Children.Add(oceanPlayHost);
        var state = new StackPanel { VerticalAlignment = VerticalAlignment.Center };
        state.Children.Add(Text(Demo.PreviewTitle,15,P("Ink")));
        state.Children.Add(Text(ConsoleName(current.console) + "  ·  " + ShaderLabel(current),12,P("Muted")));
        footer.Children.Add(state);
        Grid.SetRow(footer,3); layout.Children.Add(footer);
    }
    void OceanBayNavigate(int tab) {
        achievementGallery = false;
        oceanTab = tab;
        if (tab == 6) { section = "general"; if (page == "settings") RenderPage(false); else Go("settings"); }
        else { current = prefs.library[0]; if (page == "details") RenderPage(false); else Go("details"); }
    }
    void OceanBaySelection() {
        oceanSelecting = true;
        try {
            for (int i = 0; i < oceanTabs.Count; i++)
                oceanTabs[i].IsChecked = page == "settings" ? i == 6 :
                    (page == "library" || page == "details") && i == oceanTab;
        } finally { oceanSelecting = false; }
    }
    FrameworkElement OceanBayGamePage() {
        current = prefs.library[0];
        section = "game";
        detailsTab = oceanTab == 0 || oceanTab == 5 ? "overview" : "settings";
        var g = current;
        if (achievementGallery) return AchievementGallery();
        var area = new Grid { Margin = new Thickness(30,0,30,0) };
        area.ColumnDefinitions.Add(new ColumnDefinition());
        area.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(28) });
        area.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(280) });
        var body = new StackPanel { Margin = new Thickness(0,4,0,20) };
        var help = new StackPanel { Margin = new Thickness(22) };
        help.Children.Add(Heading(T("oceanTab" + oceanTab),22,P("Ink")));
        var summary = oceanTab == 0 ? T("oceanGameHelp") : oceanTab == 5 ? T("diagnosticsHint") : GameMenu.Text(locale.Code,
            GameMenu.Tabs[oceanTab == 1 ? 0 : oceanTab == 2 ? 1 : oceanTab == 3 ? 5 : 3] + ".about");
        var description = Text(summary,13,P("Muted")); description.TextWrapping = TextWrapping.Wrap;
        description.Margin = new Thickness(0,16,0,24); help.Children.Add(description);
        help.Children.Add(new Image { Source = fibres, Height = 240, Stretch = Stretch.UniformToFill });
        var helpFrame = new Chamfer { Fill = P("Surface"), Stroke = P("Edge"), Child = help, VerticalAlignment = VerticalAlignment.Top, ClipContent = true };
        Grid.SetColumn(helpFrame,2); area.Children.Add(helpFrame);
        if (oceanTab == 0) {
            body.Children.Add(Heading(Demo.PreviewTitle,26,P("Ink")));
            var hero = new Grid { Height = 200, Background = P("Deep") };
            hero.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(0.48,GridUnitType.Star) });
            hero.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(0.52,GridUnitType.Star) });
            hero.Children.Add(new Image { Source = ArtFor(g).Wide, Stretch = Stretch.Uniform, Margin = new Thickness(12) });
            var summaryPanel = new StackPanel { Margin = new Thickness(20), VerticalAlignment = VerticalAlignment.Center };
            summaryPanel.Children.Add(Heading(Demo.PreviewTitle,22,P("Ink")));
            summaryPanel.Children.Add(Text(T("consoleProfile") + " · " + ConsoleName(g.console),13,P("Muted")));
            var preparation = Text(ShaderLabel(g),13,ShaderBrush(g)); preparation.Margin = new Thickness(0,10,0,0);
            summaryPanel.Children.Add(preparation);
            var choose = Btn(T("chooseFolder"),AddGamesDialog,"Button",Icons.Of("folder"));
            choose.HorizontalAlignment = HorizontalAlignment.Left; choose.Margin = new Thickness(0,14,0,0); summaryPanel.Children.Add(choose);
            Grid.SetColumn(summaryPanel,1); hero.Children.Add(summaryPanel);
            var cover = new Chamfer { Child = hero, ClipContent = true, Margin = new Thickness(0,16,0,20) };
            body.Children.Add(cover);
            GameOptions(body,g);
            var actions = Card(body,T("tools"),null);
            var folder = Text(demo ? @"D:\Games\Installed title\Content" : System.IO.Path.GetDirectoryName(g.path),13,P("Muted"));
            folder.TextWrapping = TextWrapping.Wrap; actions.Children.Add(folder);
            var buttons = Actions(actions,10);
            Add(buttons,Btn(T("achievements"),delegate { achievementGallery = true; RenderPage(false); },"Button",Icons.Of("award")));
            Add(buttons,Btn(T("warmup"),delegate { Go("warmup"); },"Button",Icons.Of("sparkles")));
            Add(buttons,Btn(T("chooseFolder"),AddGamesDialog,"Button",Icons.Of("folder")));
            var language = CurrentGraphics();
            consoleValues = demo ? DemoConsoleValues() : ConsoleValues.Take(TitleHome(g));
            RecoBegin(language); NextChangedRows();
            GamePage(body,language,!language.ReadOnly,6);
            recoDiff = null;
        } else if (oceanTab == 5) {
            Tools(body,g);
            if (demo || Product.Enabled("OCEANBAY_SAVE_HISTORY")) { SaveFilesCard(body); Saves(body); }
            var shortcuts = Actions(body,12);
            Add(shortcuts,Btn(T("navMods"),delegate { Go("mods"); },"Button",Icons.Of("puzzle")));
            Add(shortcuts,Btn(T("settings"),delegate { section = "diagnostics"; Go("settings"); },"Button",Icons.Of("info")));
        } else {
            gamePage = oceanTab == 1 ? 0 : oceanTab == 2 ? 1 : oceanTab == 3 ? 5 : 3;
            var graphics = CurrentGraphics();
            consoleValues = demo ? DemoConsoleValues() : ConsoleValues.Take(TitleHome(g));
            RecoBegin(graphics); NextChangedRows();
            GamePage(body,graphics,!graphics.ReadOnly,gamePage);
            if (oceanTab == 2) GamePage(body,graphics,!graphics.ReadOnly,2);
            if (oceanTab == 3) GamePage(body,graphics,!graphics.ReadOnly,7);
            if (oceanTab == 4) { GamePage(body,graphics,!graphics.ReadOnly,4); GamePage(body,graphics,!graphics.ReadOnly,8); }
            recoDiff = null;
        }
        area.Children.Add(Scroll(body));
        return area;
    }
}
}
