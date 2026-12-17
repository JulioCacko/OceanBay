// Copyright (C) 2026 OceanBay contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.IO;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using System.Windows.Threading;

namespace OceanBay {
internal sealed partial class Shell {
    static void MotionPump(int milliseconds) {
        var frame = new DispatcherFrame();
        var timer = new DispatcherTimer(DispatcherPriority.Render) { Interval = TimeSpan.FromMilliseconds(milliseconds) };
        timer.Tick += delegate { timer.Stop(); frame.Continue = false; };
        timer.Start(); Dispatcher.PushFrame(frame);
    }

    internal static void OceanBayMotionChecks() {
        UiContext();
        bool savedStill = Motion.Still, savedHeld = Motion.Held;
        Window window = null;
        string output = Environment.GetEnvironmentVariable("OCEANBAY_TEST_SCREENSHOTS");
        try {
            Motion.Still = false;
            if (Motion.Held) Motion.Release();
            var caption = new TextBlock { Foreground = Brushes.White, FontSize = 20, Margin = new Thickness(24),
                Text = "OceanBay animation verification — isolated test fixture", TextWrapping = TextWrapping.Wrap };
            var card = new StackPanel { VerticalAlignment = VerticalAlignment.Center };
            card.Children.Add(Theme.Logo(128,new SolidColorBrush(Color.FromRgb(255,119,184))));
            card.Children.Add(new TextBlock { Text = "OceanBay", FontSize = 28, Foreground = Brushes.White,
                HorizontalAlignment = HorizontalAlignment.Center });
            var stage = new Grid { Width = 720, Height = 440,
                Background = new SolidColorBrush(Color.FromRgb(45,25,56)) };
            stage.Children.Add(card); stage.Children.Add(caption);
            window = new Window { Content = stage, Width = 720, Height = 440, Left = -30000, Top = -30000,
                WindowStyle = WindowStyle.None, ShowActivated = false, ShowInTaskbar = false };
            window.Show(); MotionPump(60);
            Action<string> capture = name => {
                if (String.IsNullOrEmpty(output)) return;
                Directory.CreateDirectory(output);
                stage.Measure(new Size(720,440)); stage.Arrange(new Rect(0,0,720,440)); stage.UpdateLayout();
                var bitmap = new RenderTargetBitmap(720,440,96,96,PixelFormats.Pbgra32); bitmap.Render(stage);
                var png = new PngBitmapEncoder(); png.Frames.Add(BitmapFrame.Create(bitmap));
                using (var file = File.Create(Path.Combine(output,name + ".png"))) png.Save(file);
            };
            Motion.Enter(card,0,0,160);
            double start = card.Opacity;
            capture("fade-start"); MotionPump(60);
            double middle = card.Opacity;
            capture("fade-middle"); MotionPump(200);
            double end = card.Opacity;
            capture("fade-end");
            if (start > 0.1 || middle < start || middle > 1 || end < 0.99)
                throw new InvalidOperationException("Entry fade did not advance to its final state.");
            card.BeginAnimation(UIElement.OpacityProperty,null); card.Opacity = 1;
            Motion.Pulse(card); MotionPump(300);
            double running = card.Opacity;
            capture("pulse-running");
            if (!card.HasAnimatedProperties || running >= 1 || running < 0.74)
                throw new InvalidOperationException("Pulse did not run within its opacity bounds.");
            Motion.Hold(); double held = card.Opacity; MotionPump(120);
            capture("pulse-held");
            if (!Motion.Held || card.HasAnimatedProperties || card.Opacity != held)
                throw new InvalidOperationException("Held animations continued running.");
            Motion.Release(); MotionPump(200);
            if (Motion.Held || !card.HasAnimatedProperties || card.Opacity >= 1)
                throw new InvalidOperationException("Visible animation did not resume.");
            Motion.Hold(); Motion.Still = true; card.Opacity = 0.4;
            Motion.To(card,UIElement.OpacityProperty,1,400);
            caption.Text = "OceanBay reduced-motion verification — final state immediately";
            capture("reduced-motion");
            if (card.Opacity != 1 || card.HasAnimatedProperties)
                throw new InvalidOperationException("Reduced-motion mode left an animation running.");
            Console.WriteLine("oceanBayMotion: fade {0:F3}/{1:F3}/{2:F3}; pulse {3:F3}; hold, resume and reduced motion OK",start,middle,end,running);
        } finally {
            Motion.Hold();
            if (window != null) window.Close();
            Motion.Still = savedStill;
            if (!savedHeld) Motion.Release();
        }
    }
}
}
