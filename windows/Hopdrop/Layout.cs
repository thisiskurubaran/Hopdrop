using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Markup;
using Microsoft.UI.Xaml.Shapes;
using Windows.Foundation;

namespace Hopdrop;

/// <summary>As many side by side as fit. All in one row are as high as the highest.</summary>
public sealed partial class Tiles : Panel
{
    public double Least { get; set; } = 136;
    public int Most { get; set; } = 5;
    public double Gap { get; set; } = 12;

    private List<UIElement[]> rows = [];
    private double cell;

    protected override Size MeasureOverride(Size space)
    {
        var width = double.IsInfinity(space.Width) ? 600 : space.Width;
        var columns = Math.Clamp((int)((width + Gap) / (Least + Gap)), 1, Most);
        cell = Math.Max(0, (width - Gap * (columns - 1)) / columns);
        rows = [.. Children.Where(child => child.Visibility == Visibility.Visible).Chunk(columns)];
        foreach (var child in Children) child.Measure(new(cell, double.PositiveInfinity));
        return new(width, rows.Sum(Highest) + Gap * Math.Max(0, rows.Count - 1));
    }

    protected override Size ArrangeOverride(Size space)
    {
        double top = 0;
        foreach (var row in rows)
        {
            var height = Highest(row);
            for (var i = 0; i < row.Length; i++) row[i].Arrange(new(i * (cell + Gap), top, cell, height));
            top += height + Gap;
        }
        return space;
    }

    private static double Highest(UIElement[] row) => row.Max(child => child.DesiredSize.Height);
}

/// <summary>A picture, then words: beside it where there is room, otherwise below.</summary>
public sealed partial class Hero : Panel
{
    private const double Picture = 320;
    private bool beside;

    protected override Size MeasureOverride(Size space)
    {
        var width = double.IsInfinity(space.Width) ? 600 : space.Width;
        beside = width >= 580;
        var (picture, words) = (Children[0], Children[1]);
        picture.Measure(new(beside ? Picture : width, double.PositiveInfinity));
        words.Measure(new(beside ? width - Picture : width, double.PositiveInfinity));
        var (one, two) = (picture.DesiredSize.Height, words.DesiredSize.Height);
        return new(width, beside ? Math.Max(one, two) : one + two);
    }

    protected override Size ArrangeOverride(Size space)
    {
        var (picture, words) = (Children[0], Children[1]);
        var (one, two) = (picture.DesiredSize.Height, words.DesiredSize.Height);
        picture.Arrange(new(0, 0, beside ? Picture : space.Width, one));
        if (beside) words.Arrange(new(Picture, (space.Height - two) / 2, space.Width - Picture, two));
        else words.Arrange(new(0, one, space.Width, two));
        return space;
    }
}

/// <summary>One row of a card: a symbol, a title with a detail, and something at the end.</summary>
[ContentProperty(Name = nameof(End))]
public sealed partial class Line : Grid
{
    private readonly TextBlock title = new() { TextWrapping = TextWrapping.Wrap };
    private readonly TextBlock detail = new() { Style = Ui.Style("SmallText"), Visibility = Visibility.Collapsed };
    private readonly FontIcon icon = new() { Style = Ui.Style("SoftIcon") };
    private readonly Border chip = new() { Style = Ui.Style("SoftChip"), Visibility = Visibility.Collapsed };
    private readonly Border end = new() { VerticalAlignment = VerticalAlignment.Center };

    public string Title { get => title.Text; set => title.Text = value; }
    public string Detail { get => detail.Text; set { detail.Text = value; detail.Visibility = Ui.Show(value != ""); } }
    public string Glyph { get => icon.Glyph; set { icon.Glyph = value; chip.Visibility = Ui.Show(value != ""); } }
    /// <summary>Amber, for every second symbol.</summary>
    public bool Warm
    {
        get => chip.Style == Ui.Style("WarmChip");
        set => (chip.Style, icon.Style) = (Ui.Style(value ? "WarmChip" : "SoftChip"), Ui.Style(value ? "WarmIcon" : "SoftIcon"));
    }
    public UIElement? End { get => end.Child; set => end.Child = value; }

    public Line()
    {
        MinHeight = 60;
        ColumnSpacing = 14;
        Padding = new(12, 10, 14, 10);
        ColumnDefinitions.Add(new() { Width = GridLength.Auto });
        ColumnDefinitions.Add(new() { Width = new(1, GridUnitType.Star) });
        ColumnDefinitions.Add(new() { Width = GridLength.Auto });
        chip.Child = icon;
        var words = new StackPanel { VerticalAlignment = VerticalAlignment.Center };
        words.Children.Add(title);
        words.Children.Add(detail);
        SetColumn(words, 1);
        SetColumn(end, 2);
        Children.Add(chip);
        Children.Add(words);
        Children.Add(end);
    }
}

/// <summary>A device, what it looks like, and what a click does.</summary>
public sealed partial class DeviceCard : Button
{
    private readonly FontIcon? check;
    private readonly string label;

    public Device Device { get; }

    /// <param name="chosen">Null unless several devices are being chosen.</param>
    public DeviceCard(Device device, bool favorite, bool? chosen)
    {
        Device = device;
        var model = device.Model != "" && !device.Name.Contains(device.Model, StringComparison.OrdinalIgnoreCase);
        label = device.Name + (model ? $", {device.Model}" : "") + (favorite ? ", favorite" : "");

        var picture = new Grid { Height = 96 };
        picture.Children.Add(new Border { Style = Ui.Style("Picture") });
        picture.Children.Add(new DeviceArt
        {
            Kind = device.Shape, Side = 68, HorizontalAlignment = HorizontalAlignment.Center, VerticalAlignment = VerticalAlignment.Center,
        });
        if (favorite) picture.Children.Add(new FontIcon
        {
            Style = Ui.Style("StarIcon"), Glyph = "\uE735", Margin = new(10),
            HorizontalAlignment = HorizontalAlignment.Right, VerticalAlignment = VerticalAlignment.Top,
        });
        var words = new StackPanel { Margin = new(4, 12, 4, 12) };
        words.Children.Add(new TextBlock
        {
            Text = device.Name, Style = Ui.Style("BodyStrongTextBlockStyle"), TextAlignment = TextAlignment.Center,
            TextWrapping = TextWrapping.Wrap, TextTrimming = TextTrimming.CharacterEllipsis, MaxLines = 2,
        });
        if (model) words.Children.Add(new TextBlock
        {
            Text = device.Model, Style = Ui.Style("SmallText"), TextAlignment = TextAlignment.Center,
            TextTrimming = TextTrimming.CharacterEllipsis, MaxLines = 1,
        });
        UIElement action;
        if (chosen is null) action = new Border
        {
            Style = Ui.Style("PrimaryFace"), Child = new TextBlock { Text = "Send", Style = Ui.Style("PrimaryText") },
        };
        else action = check = new FontIcon { Style = Ui.Style("SoftIcon"), Height = 36 };

        var all = new Grid();
        all.RowDefinitions.Add(new() { Height = GridLength.Auto });
        all.RowDefinitions.Add(new() { Height = new(1, GridUnitType.Star) });
        all.RowDefinitions.Add(new() { Height = GridLength.Auto });
        Grid.SetRow(words, 1);
        Grid.SetRow((FrameworkElement)action, 2);
        all.Children.Add(picture);
        all.Children.Add(words);
        all.Children.Add(action);
        Content = all;
        Choose(chosen);
    }

    public void Choose(bool? chosen)
    {
        Style = Ui.Style(chosen == true ? "ChosenCardButton" : "CardButton");
        if (check is not null) check.Glyph = chosen == true ? "\uE73D" : "\uE739";
        AutomationProperties.SetName(this, label + (chosen == true ? ", selected" : chosen == false ? ", not selected" : ""));
    }
}

/// <summary>Short names for what the code builds often.</summary>
internal static class Ui
{
    public static Style Style(string name) => (Style)Application.Current.Resources[name];
    public static Visibility Show(bool yes) => yes ? Visibility.Visible : Visibility.Collapsed;

    public static FontIcon More => new() { Glyph = "\uE76C", Style = Style("SecondIcon") };

    public static Button Press(string label, string style, Action click)
    {
        var button = new Button { Content = label, Style = Style(style) };
        button.Click += (_, _) => click();
        return button;
    }

    /// <summary>A row that can be clicked as a whole.</summary>
    public static Button Row(Line line, Action<FrameworkElement> click)
    {
        var button = new Button { Style = Style("RowButton"), Content = line };
        AutomationProperties.SetName(button, line.Detail == "" ? line.Title : $"{line.Title}, {line.Detail}");
        button.Click += (_, _) => click(button);
        return button;
    }

    /// <summary>Rows with thin lines between them.</summary>
    public static void Fill(this StackPanel card, IEnumerable<UIElement> rows)
    {
        card.Children.Clear();
        foreach (var row in rows)
        {
            if (card.Children.Count > 0) card.Children.Add(new Border { Style = Style("Divider") });
            card.Children.Add(row);
        }
    }

    /// <summary>Where the next device would be.</summary>
    public static Button AddressCard(Action click)
    {
        var words = new StackPanel { Spacing = 10, VerticalAlignment = VerticalAlignment.Center, Margin = new(8) };
        words.Children.Add(new FontIcon { Glyph = "\uE710", Style = Style("SecondIcon"), FontSize = 20 });
        words.Children.Add(new TextBlock { Text = "Enter an address", Style = Style("SecondText"), TextAlignment = TextAlignment.Center });
        var all = new Grid { MinHeight = 160 };
        all.Children.Add(new Rectangle { Style = Style("Dashed"), StrokeDashArray = [4, 3.4] });
        all.Children.Add(words);
        var card = new Button { Style = Style("EmptyCardButton"), Content = all };
        AutomationProperties.SetName(card, "Enter an address");
        card.Click += (_, _) => click();
        return card;
    }
}
