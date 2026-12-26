using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Microsoft.UI.Xaml.Media.Animation;
using Microsoft.UI.Xaml.Shapes;
using Windows.Foundation;
using Windows.UI.ViewManagement;
using Path = Microsoft.UI.Xaml.Shapes.Path;

namespace Hopdrop;

/// <summary>What the drawings share. They look like those on the other systems.</summary>
internal static class Draw
{
    private static readonly AccessibilitySettings access = new();

    /// <summary>A color of App.xaml in the theme that the element has.</summary>
    public static Brush Color(FrameworkElement at, string name)
    {
        var theme = access.HighContrast ? "HighContrast"
            : at.ActualTheme == ElementTheme.Dark ? "Dark" : "Light";
        return (Brush)((ResourceDictionary)Application.Current.Resources.ThemeDictionaries[theme])[name + "Brush"];
    }

    public static bool Moves => new UISettings().AnimationsEnabled;

    public static void Put(this Canvas canvas, UIElement child, double x, double y)
    {
        Canvas.SetLeft(child, x);
        Canvas.SetTop(child, y);
        canvas.Children.Add(child);
    }

    /// <summary>The upper half of a circle, up to a fraction of the way from left to right.</summary>
    public static PathGeometry Arch(Point center, double radius, double fraction = 1, bool closed = false)
    {
        var angle = Math.PI * (1 + fraction);
        var figure = new PathFigure { StartPoint = new(center.X - radius, center.Y), IsClosed = closed, IsFilled = closed };
        figure.Segments.Add(new ArcSegment
        {
            Point = new(center.X + Math.Cos(angle) * radius, center.Y + Math.Sin(angle) * radius),
            Size = new(radius, radius), SweepDirection = SweepDirection.Clockwise,
        });
        var arch = new PathGeometry();
        arch.Figures.Add(figure);
        return arch;
    }

    public static Path Line(Geometry shape, Brush color, double width) => new()
    {
        Data = shape, Stroke = color, StrokeThickness = width,
        StrokeStartLineCap = PenLineCap.Round, StrokeEndLineCap = PenLineCap.Round,
    };

    public static Ellipse Dot(double size, Brush color) => new() { Width = size, Height = size, Fill = color };

    /// <summary>The logo: an h, whose arch lets a drop fall. The same shape as in brand/.</summary>
    public static Canvas Logo(FrameworkElement at, double width, bool on, double pale)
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
        var logo = new Canvas { Width = width, Height = 656 * unit, Opacity = on ? 1 : pale };
        logo.Put(Line(letter, Color(at, "OnBrand"), 112 * unit), 0, 0);
        var drop = To(584, 684);
        logo.Put(Dot(156 * unit, Color(at, on ? "Amber" : "OnBrand")), drop.X, drop.Y);
        return logo;
    }

    /// <summary>There and back forever, slowing down at both ends.</summary>
    public static Storyboard Swing(DependencyObject target, string property, double from, double to, double seconds, double after = 0)
    {
        var swing = new DoubleAnimation
        {
            From = from, To = to, Duration = new(TimeSpan.FromSeconds(seconds)), BeginTime = TimeSpan.FromSeconds(after),
            AutoReverse = true, RepeatBehavior = RepeatBehavior.Forever,
            EasingFunction = new SineEase { EasingMode = EasingMode.EaseInOut },
        };
        Storyboard.SetTarget(swing, target);
        Storyboard.SetTargetProperty(swing, property);
        var board = new Storyboard();
        board.Children.Add(swing);
        return board;
    }

    /// <summary>A dot on the arch, and the turn that moves it along.</summary>
    public static RotateTransform PutOnArch(this Canvas canvas, Ellipse dot, Point center, double radius, double degrees)
    {
        var half = dot.Width / 2;
        // Turns around the middle of the arch, seen from the dot's own corner.
        var turn = new RotateTransform { CenterX = radius + half, CenterY = half, Angle = degrees };
        dot.RenderTransform = turn;
        canvas.Put(dot, center.X - radius - half, center.Y - half);
        return turn;
    }
}

/// <summary>A small drawing of a device, with the logo on its screen.</summary>
public sealed partial class DeviceArt : Canvas
{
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
        Children.Clear();
        (Width, Height) = (side * 1.08, side * 0.82);
        var frame = Draw.Color(this, "Case");
        switch (kind)
        {
            case "phone": Screen(0.42, 0.82, 0.105, 0.25, 0); break;
            case "tablet": Screen(0.62, 0.80, 0.07, 0.3, 0); break;
            case "desktop":
                Box(0.16, 0.12, 0, 0.045, frame, 0.75);
                Box(0.4, 0.045, 0.0225, 0, frame);
                Screen(0.98, 0.62, 0.05, 0.32, 0.165);
                break;
            default:
                Box(1.06, 0.06, 0.03, 0, frame, 0.75);
                Screen(0.86, 0.58, 0.05, 0.29, 0.06);
                break;
        }
    }

    /// <summary>In parts of the side, centered, and that far above the bottom.</summary>
    private void Box(double width, double height, double corner, double above, Brush color, double opacity = 1) => this.Put(
        new Rectangle
        {
            Width = width * side, Height = height * side, RadiusX = corner * side, RadiusY = corner * side, Fill = color, Opacity = opacity,
        },
        (Width - width * side) / 2, Height - (above + height) * side);

    private void Screen(double width, double height, double corner, double mark, double above)
    {
        const double edge = 0.03;
        Box(width, height, corner, above, Draw.Color(this, "Case"));
        Box(width - 2 * edge, height - 2 * edge, corner - 0.025, above + edge, Draw.Color(this, on ? "Brand" : "Off"));
        var logo = Draw.Logo(this, mark * side, on, 0.7);
        this.Put(logo, (Width - logo.Width) / 2, Height - (above + height / 2) * side - logo.Height / 2);
    }
}

/// <summary>The logo in front of its own arch, which goes out in even bands, while the
/// drop hops along the outer one.</summary>
public sealed partial class Beacon : Grid
{
    private readonly Canvas back = new();
    private readonly Grid tile = new()
    {
        Width = 52, Height = 52, CornerRadius = new(12),
        HorizontalAlignment = HorizontalAlignment.Center, VerticalAlignment = VerticalAlignment.Bottom, Margin = new(0, 0, 0, 16),
    };
    private readonly List<Storyboard> moving = [];
    private bool on = true;

    public bool On { get => on; set { if (on != value) { on = value; Render(); } } }
    /// <summary>Looking for others: the bands light up outwards. Otherwise inwards.</summary>
    public bool Searching { get; set; }

    public Beacon()
    {
        Height = 172;
        CornerRadius = new(16);
        Children.Add(back);
        Children.Add(tile);
        SizeChanged += (_, _) => Render();
        Loaded += (_, _) => Render();
        ActualThemeChanged += (_, _) => Render();
        Unloaded += (_, _) => Stop();
    }

    private void Stop()
    {
        foreach (var board in moving) board.Stop();
        moving.Clear();
    }

    private void Render()
    {
        Stop();
        back.Children.Clear();
        Background = Draw.Color(this, on ? "Soft" : "Quiet");
        tile.Background = Draw.Color(this, on ? "Brand" : "Off");
        tile.Children.Clear();
        var logo = Draw.Logo(this, 31, on, 0.8);
        (logo.HorizontalAlignment, logo.VerticalAlignment) = (HorizontalAlignment.Center, VerticalAlignment.Center);
        tile.Children.Add(logo);
        if (ActualWidth < 60) return;
        var center = new Point(ActualWidth / 2, Height);
        var outer = Math.Min(Height - 20, ActualWidth / 2 - 16);
        var lively = on && Draw.Moves;
        for (var band = 0; band < 3; band++)
        {
            var arch = new Path
            {
                Data = Draw.Arch(center, outer * (1 - 0.24 * band), closed: true), Fill = Draw.Color(this, on ? "Accent" : "Second"), Opacity = 0.085,
            };
            back.Put(arch, 0, 0);
            // One after the other. Band 0 is the outer one.
            if (lively) moving.Add(Draw.Swing(arch, "Opacity", 0.07, 0.15, 1.4, (Searching ? 2 - band : band) * 0.45));
        }
        if (on)
        {
            var turn = back.PutOnArch(Draw.Dot(16, Draw.Color(this, "Amber")), center, outer, 125);
            if (lively) moving.Add(Draw.Swing(turn, "Angle", 11, 169, 1.8));
        }
        foreach (var board in moving) board.Begin();
    }
}

/// <summary>From one device to the other, over the arch.</summary>
public sealed partial class Journey : Canvas
{
    private const double Side = 92, Stroke = 9, Across = Side * 2.1, Radius = (Across - Stroke * 2.4) / 2;
    private readonly DeviceArt start = new() { Side = Side }, end = new() { Side = Side };
    private readonly Canvas arch = new();
    private readonly TextBlock percent = new()
    {
        Width = Across, TextAlignment = TextAlignment.Center, FontSize = 28, FontWeight = Microsoft.UI.Text.FontWeights.Bold,
    };
    private Storyboard? waiting;
    private double? fraction;

    public string From { set => start.Kind = value; }
    public string To { set => end.Kind = value; }
    /// <summary>How far it is. Without one, the dot hops to and fro while something is awaited.</summary>
    public double? Fraction { get => fraction; set { if (fraction != value) { fraction = value; Render(); } } }

    public Journey()
    {
        const double wide = Side * (1.08 * 2 + 0.95), top = Across / 1.86;
        (Width, Height) = (wide, top + 14 + Side * 0.82);
        HorizontalAlignment = HorizontalAlignment.Center;
        this.Put(arch, (wide - Across) / 2, 0);
        this.Put(percent, (wide - Across) / 2, top - 50);
        this.Put(start, 0, top + 14);
        this.Put(end, wide - Side * 1.08, top + 14);
        Loaded += (_, _) => Render();
        ActualThemeChanged += (_, _) => Render();
        Unloaded += (_, _) => { waiting?.Stop(); waiting = null; };
    }

    private void Render()
    {
        waiting?.Stop();
        waiting = null;
        arch.Children.Clear();
        var center = new Point(Across / 2, Across / 1.86 - Stroke);
        arch.Put(Draw.Line(Draw.Arch(center, Radius), Draw.Color(this, "Soft"), Stroke), 0, 0);
        var far = Math.Clamp(fraction ?? 0.7, 0, 1);
        if (fraction > 0.002) arch.Put(Draw.Line(Draw.Arch(center, Radius, far), Draw.Color(this, "Brand"), Stroke), 0, 0);
        var turn = arch.PutOnArch(Draw.Dot(Stroke * 2.4, Draw.Color(this, "Amber")), center, Radius, far * 180);
        percent.Text = fraction is { } known ? $"{Math.Floor(Math.Clamp(known, 0, 1) * 100)}%" : "";
        if (fraction is null && Draw.Moves)
        {
            waiting = Draw.Swing(turn, "Angle", 0, 180, 1.1);
            waiting.Begin();
        }
    }
}
