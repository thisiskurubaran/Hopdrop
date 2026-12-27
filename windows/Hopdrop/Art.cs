using System.Diagnostics;
using System.Runtime.InteropServices.WindowsRuntime;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Automation.Peers;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Microsoft.UI.Xaml.Media.Imaging;
using Microsoft.UI.Xaml.Shapes;
using Windows.Foundation;
using Windows.UI.ViewManagement;
using Path = Microsoft.UI.Xaml.Shapes.Path;
using Tint = Windows.UI.Color;

namespace Hopdrop;

// Everything is drawn with points of light, as on Android and the website. Flat, and nothing is blurred.

/// <summary>What the drawings share.</summary>
internal static class Draw
{
    private static readonly AccessibilitySettings access = new();
    private static readonly UISettings system = new();

    /// <summary>A color of App.xaml in the theme that the element has.</summary>
    public static Brush Color(FrameworkElement at, string name)
    {
        var theme = access.HighContrast ? "HighContrast"
            : at.ActualTheme == ElementTheme.Dark ? "Dark" : "Light";
        return (Brush)((ResourceDictionary)Application.Current.Resources.ThemeDictionaries[theme])[name + "Brush"];
    }

    public static Tint Shade(FrameworkElement at, string name) => ((SolidColorBrush)Color(at, name)).Color;

    /// <summary>People can turn off all animations in the settings of Windows.</summary>
    public static bool Moves => system.AnimationsEnabled;

    public static void Put(this Canvas canvas, UIElement child, double x, double y)
    {
        Canvas.SetLeft(child, x);
        Canvas.SetTop(child, y);
        canvas.Children.Add(child);
    }

    public static double Ease(double t)
    {
        t = Math.Clamp(t, 0, 1);
        return t * t * (3 - 2 * t);
    }

    /// <summary>The logo: an h, whose arch lets a drop fall. The same shape as in brand/.</summary>
    public static Canvas Logo(double width, Brush color, Brush drop)
    {
        var unit = width / 624;
        Point To(double x, double y) => new((x - 201) * unit, (y - 184) * unit);
        var letter = new PathGeometry();
        var stem = new PathFigure { StartPoint = To(342, 240), IsFilled = false };
        stem.Segments.Add(new LineSegment { Point = To(342, 784) });
        var arch = new PathFigure { StartPoint = To(342, 560), IsFilled = false };
        arch.Segments.Add(new ArcSegment { Point = To(662, 560), Size = new(160 * unit, 160 * unit), SweepDirection = SweepDirection.Clockwise });
        letter.Figures.Add(stem);
        letter.Figures.Add(arch);
        var logo = new Canvas { Width = width, Height = 656 * unit };
        logo.Put(new Path
        {
            Data = letter, Stroke = color, StrokeThickness = 112 * unit,
            StrokeStartLineCap = PenLineCap.Round, StrokeEndLineCap = PenLineCap.Round,
        }, 0, 0);
        var corner = To(584, 684);
        logo.Put(new Ellipse { Width = 156 * unit, Height = 156 * unit, Fill = drop }, corner.X, corner.Y);
        return logo;
    }
}

/// <summary>A picture made of points. Thousands of shapes would be slow, so the
/// points go into a bitmap, one pixel at a time.</summary>
internal sealed class Dots
{
    private WriteableBitmap? bitmap;
    private byte[] pixels = [];
    private int wide, high;
    private double scale = 1;

    /// <summary>Shows what was drawn. Screen readers skip it.</summary>
    public Image Image { get; } = new() { Stretch = Stretch.Fill, IsHitTestVisible = false };

    public Dots() => AutomationProperties.SetAccessibilityView(Image, AccessibilityView.Raw);

    /// <summary>Starts an empty picture of this size, as sharp as the screen of the element.</summary>
    public void Begin(FrameworkElement at, double width, double height)
    {
        scale = at.XamlRoot?.RasterizationScale ?? 1;
        var (w, h) = (Math.Max(1, (int)Math.Ceiling(width * scale)), Math.Max(1, (int)Math.Ceiling(height * scale)));
        if (bitmap is null || w != wide || h != high)
        {
            (wide, high) = (w, h);
            bitmap = new WriteableBitmap(w, h);
            pixels = new byte[w * h * 4];
            Image.Source = bitmap;
        }
        else Array.Clear(pixels);
        (Image.Width, Image.Height) = (w / scale, h / scale);
    }

    /// <summary>A round point with a smooth edge.</summary>
    public void Put(double x, double y, double radius, Tint color)
    {
        x *= scale;
        y *= scale;
        radius = Math.Max(0.55, radius * scale);
        var (left, right) = (Math.Max(0, (int)Math.Floor(x - radius - 1)), Math.Min(wide - 1, (int)Math.Ceiling(x + radius + 1)));
        var (top, bottom) = (Math.Max(0, (int)Math.Floor(y - radius - 1)), Math.Min(high - 1, (int)Math.Ceiling(y + radius + 1)));
        for (var row = top; row <= bottom; row++)
        {
            for (var column = left; column <= right; column++)
            {
                var (across, down) = (column + 0.5 - x, row + 0.5 - y);
                var part = Math.Min(1, radius + 0.5 - Math.Sqrt(across * across + down * down));
                if (part <= 0) continue;
                var at = (row * wide + column) * 4;
                pixels[at] = Mix(pixels[at], color.B, part);
                pixels[at + 1] = Mix(pixels[at + 1], color.G, part);
                pixels[at + 2] = Mix(pixels[at + 2], color.R, part);
                pixels[at + 3] = Mix(pixels[at + 3], 255, part);
            }
        }
    }

    private static byte Mix(byte old, byte wanted, double part) => (byte)(old + (wanted - old) * part + 0.5);

    public void End()
    {
        if (bitmap is null) return;
        using (var stream = bitmap.PixelBuffer.AsStream()) stream.Write(pixels, 0, pixels.Length);
        bitmap.Invalidate();
    }
}

/// <summary>Draws an element again and again, but only while somebody can see it.</summary>
internal sealed class Motion
{
    private static readonly Stopwatch clock = Stopwatch.StartNew();
    private static readonly TimeSpan lively = TimeSpan.FromMilliseconds(33), resting = TimeSpan.FromMilliseconds(500);

    /// <summary>Set while the window is minimized.</summary>
    public static bool WindowHidden { get; set; }

    private readonly FrameworkElement owner;
    private readonly Action<double?> draw;
    private readonly DispatcherTimer timer = new() { Interval = lively };
    private bool runs = true;

    /// <param name="draw">Gets the seconds, or null for a still picture.</param>
    public Motion(FrameworkElement owner, Action<double?> draw)
    {
        (this.owner, this.draw) = (owner, draw);
        timer.Tick += (_, _) => Step();
        owner.Loaded += (_, _) => Refresh();
        owner.Unloaded += (_, _) => timer.Stop();
        owner.ActualThemeChanged += (_, _) => Refresh();
    }

    public bool Runs { get => runs; set { if (runs != value) { runs = value; Refresh(); } } }

    public void Refresh()
    {
        if (!owner.IsLoaded) return;
        if (runs && Draw.Moves)
        {
            draw(clock.Elapsed.TotalSeconds);
            timer.Start();
        }
        else
        {
            timer.Stop();
            draw(null);
        }
    }

    private void Step()
    {
        if (!Draw.Moves) { Refresh(); return; }
        var seen = !WindowHidden && Seen();
        // Nothing tells when a page above it is hidden, so look for it now and then.
        var pace = seen ? lively : resting;
        if (timer.Interval != pace) timer.Interval = pace;
        if (seen) draw(clock.Elapsed.TotalSeconds);
    }

    private bool Seen()
    {
        for (DependencyObject? one = owner; one is not null; one = VisualTreeHelper.GetParent(one))
            if (one is UIElement element && element.Visibility != Visibility.Visible) return false;
        return true;
    }
}

/// <summary>The logo standing on a wide floor of points. A drop falls from its arch and
/// sends a wave across the floor, more often while searching.</summary>
public sealed partial class Scene : Grid
{
    private const double Unit = 0.0042, DropX = (662 - 502) * Unit, Far = 11;
    /// <summary>Both rhythms and the slow turn fit into this a whole number of times.</summary>
    private const double Period = 14.4;
    private static readonly List<(double X, double Y)> letter = Letter(), drop = Round();

    private readonly Dots dots = new();
    private readonly Motion motion;
    private bool on = true;

    public bool On { get => on; set { if (on != value) { on = value; motion.Runs = value; } } }
    public bool Searching { get; set; }

    public Scene()
    {
        Height = 190;
        var back = new Canvas();
        back.Children.Add(dots.Image);
        Children.Add(back);
        motion = new Motion(this, Render);
        SizeChanged += (_, _) => motion.Refresh();
    }

    /// <summary>The logo's letter as points, with the ground at 0.</summary>
    private static List<(double, double)> Letter()
    {
        List<(double, double)> spots = [];
        for (var y = 184; y <= 840; y += 25)
        {
            for (var x = 286; x <= 718; x += 25)
            {
                double px = x + 6, py = y + 3;
                var stem = Length(px - 342, py - Math.Clamp(py, 240, 784));
                var arch = py <= 560 ? Math.Abs(Length(px - 502, py - 560) - 160) : Length(px - 662, py - 560);
                if (Math.Min(stem, arch) <= 54) spots.Add(((px - 502) * Unit, (840 - py) * Unit));
            }
        }
        return spots;
    }

    private static List<(double, double)> Round()
    {
        List<(double, double)> spots = [];
        for (var ring = 0; ring <= 3; ring++)
        {
            var count = ring == 0 ? 1 : ring * 7;
            for (var i = 0; i < count; i++)
            {
                var angle = i * 2 * Math.PI / count;
                spots.Add((Math.Cos(angle) * ring * 24 * Unit, Math.Sin(angle) * ring * 24 * Unit));
            }
        }
        return spots;
    }

    private static double Length(double x, double y) => Math.Sqrt(x * x + y * y);

    private void Render(double? time)
    {
        var (width, height) = (ActualWidth, ActualHeight);
        if (width < 40 || height < 40) return;
        var bright = Draw.Shade(this, on ? "Text" : "Off");
        var depth = Draw.Shade(this, on ? "Brand" : "Off");
        var amber = Draw.Shade(this, on ? "Amber" : "Off");
        var (near, far) = (Draw.Shade(this, "Near"), Draw.Shade(this, "Far"));
        var round = Searching ? 2.4 : 3.6;
        var now = time is { } seconds ? seconds % Period : 1.35;
        var part = now % round;
        var yaw = Math.Sin(now / Period * 2 * Math.PI) * 0.42;
        var (sy, cy) = (Math.Sin(yaw), Math.Cos(yaw));
        var (sp, cp) = (Math.Sin(0.26), Math.Cos(0.26));
        var unit = Math.Min(width / 5.2, height / 3.75);
        var (middleX, middleY) = (width / 2, height * 0.82);

        void Put(double x, double y, double z, Tint color, double radius)
        {
            var z1 = z * cy - x * sy;
            var away = Far - (z1 * cp + y * sp);
            if (away < 1) return;
            var scale = unit * Far / away;
            var atX = middleX + (x * cy + z * sy) * scale;
            var atY = middleY - (y * cp - z1 * sp) * scale;
            if (atX < 0 || atX > width || atY < 0 || atY > height) return;
            dots.Put(atX, atY, Math.Max(0.55, radius * scale), color);
        }

        dots.Begin(this, width, height);
        // The drop grows at the arch, falls, lies there as in the logo, and sinks in.
        var grown = time is null ? 1 : Draw.Ease(part / 0.45) * (1 - Draw.Ease((part - round + 0.3) / 0.3));
        var fallen = time is null ? 1 : Math.Pow(Math.Clamp((part - 0.5) / 0.32, 0, 1), 2);
        var age = part - 0.82;
        var life = Math.Min(2.4, round - 0.82);

        var wide = (int)Math.Floor(width / unit * 0.75 / 0.4) + 3;
        for (var row = -20; row <= 7; row++)
        {
            for (var column = -wide; column <= wide; column++)
            {
                var (x, z) = (column * 0.4, row * 0.4);
                double lift = 0;
                if (on && age > 0 && age < life)
                {
                    var off = Length(x - DropX, z) - age * 3.6;
                    lift = Math.Exp(-off * off * 2.6) * 0.36 * (1 - age / life);
                }
                Put(x, lift, z, lift > 0.17 ? amber : lift > 0.04 ? depth : row < -8 ? far : near, 0.012 + lift * 0.06);
            }
        }
        foreach (var (x, y) in letter)
        {
            Put(x, y, -0.13, depth, 0.019);
            Put(x, y, 0.13, bright, 0.024);
        }
        var center = (840 - (560 + 202 * fallen)) * Unit;
        if (grown > 0.01) foreach (var (x, y) in drop) Put(DropX + x * grown, center + y * grown, 0.13, amber, 0.026);
        dots.End();
    }
}

/// <summary>A symbol made of points.</summary>
public sealed partial class DotIcon : Canvas
{
    /// <summary>24 rows of 24 points each, the same symbols as on Android.</summary>
    private static readonly Dictionary<string, int[]> symbols = new()
    {
        ["Files"] =
        [
            0, 0, 0x07FE00, 0x07FF00, 0x060780, 0x0607C0, 0x0606E0, 0x0607F0, 0x0607F0, 0x060030, 0x060030, 0x060030,
            0x060030, 0x060030, 0x060030, 0x060030, 0x060030, 0x060030, 0x060030, 0x060030, 0x07FFF0, 0x07FFF0, 0, 0,
        ],
        ["Folder"] =
        [
            0, 0, 0, 0, 0x3FE000, 0x3FF000, 0x303000, 0x303FFC, 0x301FFC, 0x30000C, 0x30000C, 0x30000C,
            0x30000C, 0x30000C, 0x30000C, 0x30000C, 0x30000C, 0x30000C, 0x3FFFFC, 0x3FFFFC, 0, 0, 0, 0,
        ],
        ["Text"] =
        [
            0, 0, 0, 0, 0, 0x1FFFF8, 0x1FFFF8, 0, 0, 0, 0, 0x1FFFF8,
            0x1FFFF8, 0, 0, 0, 0, 0x1FFC00, 0x1FFC00, 0, 0, 0, 0, 0,
        ],
        ["Paste"] =
        [
            0, 0, 0x01FF80, 0x01FF80, 0x0F81F0, 0x0F81F0, 0x0DFFB0, 0x0DFFB0, 0x0C0030, 0x0C0030, 0x0C0030, 0x0C0030,
            0x0C0030, 0x0C0030, 0x0C0030, 0x0C0030, 0x0C0030, 0x0C0030, 0x0C0030, 0x0C0030, 0x0FFFF0, 0x0FFFF0, 0, 0,
        ],
    };

    private const double Side = 48;
    private readonly Dots dots = new();
    private string symbol = "Files";
    private bool warm;

    /// <summary>Files, Folder, Text or Paste.</summary>
    public string Symbol { get => symbol; set { symbol = value; Render(); } }
    public bool Warm { get => warm; set { warm = value; Render(); } }

    public DotIcon()
    {
        (Width, Height) = (Side, Side);
        Children.Add(dots.Image);
        Loaded += (_, _) => Render();
        ActualThemeChanged += (_, _) => Render();
    }

    private void Render()
    {
        if (!IsLoaded || !symbols.TryGetValue(symbol, out var rows)) return;
        var color = Draw.Shade(this, warm ? "WarmDots" : "Text");
        const double cell = Side / 24;
        dots.Begin(this, Side, Side);
        for (var y = 0; y < 24; y++)
            for (var x = 0; x < 24; x++)
                if ((rows[y] >> (23 - x) & 1) == 1) dots.Put((x + 0.5) * cell, (y + 0.5) * cell, cell * 0.36, color);
        dots.End();
    }
}

/// <summary>A device drawn with points, with the logo on its screen.</summary>
public sealed partial class DeviceArt : Canvas
{
    private const double Radius = 0.85, Step = 3.1;
    private readonly Dots dots = new();
    private string kind = "laptop";
    private double side = 84;
    private bool on = true;

    /// <summary>phone, tablet, laptop or desktop.</summary>
    public string Kind { get => kind; set { if (kind != value) { kind = value; Render(); } } }
    public double Side { get => side; set { side = value; Render(); } }
    /// <summary>Lit while the device can be reached.</summary>
    public bool On { get => on; set { if (on != value) { on = value; Render(); } } }

    public DeviceArt()
    {
        Render();
        Loaded += (_, _) => Render();
        ActualThemeChanged += (_, _) => Render();
    }

    private void Render()
    {
        (Width, Height) = (side * kind switch { "phone" => 0.46, "tablet" => 0.66, "desktop" => 1.02, _ => 1.06 }, side * 0.82);
        if (!IsLoaded) return;
        Children.Clear();
        Children.Add(dots.Image);
        dots.Begin(this, Width, Height);
        var floor = Height - Radius;
        switch (kind)
        {
            case "phone": Screen(0.42, 0.79, 0.1, 0.2, 0); break;
            case "tablet": Screen(0.62, 0.78, 0.07, 0.25, 0); break;
            case "desktop":
                Screen(0.98, 0.6, 0.05, 0.26, 0.18);
                Stand(0.12, floor - Step * 1.4);
                Stand(0.42, floor);
                break;
            default:
                Screen(0.82, 0.55, 0.05, 0.24, 0.13);
                Stand(0.92, floor - Step);
                Stand(1.02, floor);
                break;
        }
        dots.End();
    }

    /// <summary>In parts of the side, centered, and that far above the bottom.</summary>
    private void Screen(double width, double height, double corner, double mark, double above)
    {
        var top = Height - Radius - side * (above + height);
        Frame((Width - side * width) / 2, top, side * width, side * height, side * corner, Draw.Shade(this, on ? "Text" : "Off"));
        var logo = Draw.Logo(side * mark, Draw.Color(this, on ? "Text" : "Off"), Draw.Color(this, on ? "Amber" : "Off"));
        this.Put(logo, (Width - logo.Width) / 2, top + (side * height - logo.Height) / 2);
    }

    private void Stand(double width, double y)
    {
        var color = Draw.Shade(this, on ? "Accent" : "Off");
        var count = Math.Max(1, (int)Math.Round(side * width / Step));
        for (var i = 0; i <= count; i++) dots.Put(Width / 2 + side * width * ((double)i / count - 0.5), y, Radius, color);
    }

    /// <summary>An even row of points along a rounded rectangle.</summary>
    private void Frame(double left, double top, double width, double height, double corner, Tint color)
    {
        var bend = corner * Math.PI / 2;
        var (across, down) = (width - 2 * corner, height - 2 * corner);
        var (right, bottom) = (left + width, top + height);
        double[] sides = [across, bend, down, bend, across, bend, down, bend];
        var all = sides.Sum();
        var count = (int)Math.Round(all / Step);
        for (var i = 0; i < count; i++)
        {
            var at = i * all / count;
            var part = 0;
            while (part < 7 && at > sides[part]) at -= sides[part++];
            void Curve(double x, double y, double from)
            {
                var angle = from + at / corner;
                dots.Put(x + Math.Cos(angle) * corner, y + Math.Sin(angle) * corner, Radius, color);
            }
            switch (part)
            {
                case 0: dots.Put(left + corner + at, top, Radius, color); break;
                case 1: Curve(right - corner, top + corner, -Math.PI / 2); break;
                case 2: dots.Put(right, top + corner + at, Radius, color); break;
                case 3: Curve(right - corner, bottom - corner, 0); break;
                case 4: dots.Put(right - corner - at, bottom, Radius, color); break;
                case 5: Curve(left + corner, bottom - corner, Math.PI / 2); break;
                case 6: dots.Put(left, bottom - corner - at, Radius, color); break;
                default: Curve(left + corner, top + corner, Math.PI); break;
            }
        }
    }
}

/// <summary>From one device to the other, over an arch of points that light up as far as a transfer is.</summary>
public sealed partial class Journey : Canvas
{
    private const double Side = 88, Across = Side * 2.75, Top = Across / 1.92, Below = 14, Place = Side * 1.08,
        Wide = Across - Side * 1.2 + 2 * Place, Pitch = Across / 48, Turn = 4.8;
    private readonly DeviceArt start = Device(), end = Device();
    private readonly Dots dots = new();
    private readonly TextBlock percent = new()
    {
        Style = Ui.Style("DisplayText"), Width = Across, TextAlignment = TextAlignment.Center,
        FontSize = 58, LineHeight = 60, LineStackingStrategy = LineStackingStrategy.BlockLineHeight,
    };
    private readonly Motion motion;
    private double? fraction;
    /// <summary>Follows the fraction, so that the light does not jump.</summary>
    private double shown;

    public string From { set => start.Kind = value; }
    public string To { set => end.Kind = value; }
    /// <summary>How far it is. Without one, the drop goes to and fro while something is awaited.</summary>
    public double? Fraction
    {
        get => fraction;
        set
        {
            if (fraction == value) return;
            // A new transfer starts where it is, not where the last one ended.
            if (fraction is null || value < shown) shown = value ?? 0;
            fraction = value;
            percent.Text = value is { } known ? $"{Math.Floor(Math.Clamp(known, 0, 1) * 100)}%" : "";
            motion.Refresh();
        }
    }

    public Journey()
    {
        (Width, Height) = (Wide, Top + Below + Side * 0.82);
        HorizontalAlignment = HorizontalAlignment.Center;
        this.Put(dots.Image, (Wide - Across) / 2, 0);
        this.Put(percent, (Wide - Across) / 2, Top - 62);
        this.Put(Stand(start), 0, Top + Below);
        this.Put(Stand(end), Wide - Place, Top + Below);
        motion = new Motion(this, Render);
    }

    private static DeviceArt Device() => new()
    {
        Side = Side, HorizontalAlignment = HorizontalAlignment.Center, VerticalAlignment = VerticalAlignment.Bottom,
    };

    /// <summary>Each stands under its end of the arch.</summary>
    private static Grid Stand(DeviceArt device)
    {
        var place = new Grid { Width = Place, Height = Side * 0.82 };
        place.Children.Add(device);
        return place;
    }

    private void Render(double? time)
    {
        const double ball = Pitch * 1.5;
        var (lit, dim, bright, amber) = (Draw.Shade(this, "Brand"), Draw.Shade(this, "Near"), Draw.Shade(this, "Text"), Draw.Shade(this, "Amber"));
        var goal = Math.Clamp(fraction ?? 0, 0, 1);
        shown = time is null || Math.Abs(goal - shown) < 0.001 ? goal : shown + (goal - shown) * 0.15;
        var outer = Math.Min(Across / 2, Top) - ball;
        var (centerX, centerY) = (Across / 2, Top - ball);
        var known = fraction is not null;
        var head = known ? shown : time is { } swing ? (1 - Math.Cos(swing / Turn * 2 * Math.PI)) / 2 : 0.5;

        dots.Begin(this, Across, Top);
        for (var row = 0; row < 4; row++)
        {
            var radius = outer - row * Pitch;
            var count = (int)Math.Round(radius * Math.PI / Pitch);
            for (var i = 0; i <= count; i++)
            {
                var part = (double)i / count;
                var angle = Math.PI * (1 + part);
                // A light that runs along what has arrived, or a short tail around the drop.
                double glow = 0;
                if (!known) glow = Math.Exp(-(part - head) * (part - head) * 90);
                else if (time is { } now && part <= head)
                {
                    var off = part - now / 2.4 % 1 * Math.Max(head, 0.05);
                    glow = Math.Exp(-off * off * 260);
                }
                var on = known ? part <= head : glow > 0.25;
                dots.Put(centerX + Math.Cos(angle) * radius, centerY + Math.Sin(angle) * radius,
                    Pitch * (0.2 + 0.16 * glow + (on ? 0.06 : 0)), glow > 0.6 && known ? bright : on ? lit : dim);
            }
        }
        var way = Math.PI * (1 + head);
        dots.Put(centerX + Math.Cos(way) * (outer - 1.5 * Pitch), centerY + Math.Sin(way) * (outer - 1.5 * Pitch), ball, amber);
        dots.End();
    }
}
