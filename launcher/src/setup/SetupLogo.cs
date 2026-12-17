// Copyright (C) 2026 the Kelvaroq contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;

namespace OceanBay {
internal sealed class SetupLogo {
    internal readonly FrameworkElement View;
    internal static bool Available { get { return true; } }

    internal SetupLogo(double size) {
        View = new Border {
            Width = size, Height = size, IsHitTestVisible = false,
            Child = Theme.Logo(size * 0.62,new SolidColorBrush(Color.FromRgb(255,119,184)))
        };
        View.RenderTransformOrigin = new Point(0.5,0.5);
    }

    internal void Fill(double fraction) {
        View.Opacity = 0.65 + 0.35 * Math.Max(0,Math.Min(1,fraction));
    }
    internal void Pose(double turn,double tilt,double size,double? glintAt,double strength = 1) {
        double scale = Motion.Still ? 1 : 0.92 + 0.08 * Math.Max(0,Math.Min(1,size));
        View.RenderTransform = new ScaleTransform(scale,scale);
    }
    internal void Reveal() { Motion.Enter(View,0,0,240); }
    internal void Celebrate() { Motion.Enter(View,0,0,180); }
}
}
