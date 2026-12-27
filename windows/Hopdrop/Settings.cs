using System.Text.Json.Nodes;
using Microsoft.UI.Windowing;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.Windows.Storage.Pickers;

namespace Hopdrop;

/// <summary>The Settings page.</summary>
public sealed partial class MainWindow
{
    /// <summary>While the page follows the status, its controls report changes too.</summary>
    private bool matching;
    private string shownPaired = "-";
    private string shownNetworks = "";
    private List<NetworkCard> networks = [];

    private void RenderSettings(Status now)
    {
        MyPicture.Kind = now.Kind;
        MyAddress.Text = now.Address == "" ? "Not connected" : $"{now.Address} (#{now.Address[(now.Address.LastIndexOf('.') + 1)..]})";
        Match(AutoAccept, now.AutoAccept);
        Match(AcceptAll, now.AcceptAll);
        Match(AskPin, now.Pin is not null);
        Match(KeepHistory, now.KeepHistory);
        Match(LocalOnly, now.LocalOnly);
        OwnPin.Visibility = Ui.Show(now.Pin is not null);
        OwnPinLine.Detail = now.Pin ?? "";
        SaveFolder.Detail = now.Folder;
        UseDownloads.Visibility = Ui.Show(now.OwnFolder);
        PortLine.Detail = now.OwnPort is not { } port ? "Automatic"
            : now.Port is { } used && used != port ? $"{port} (now {used})" : $"{port}";
        Match(SearchTime, $"{now.SearchMs}");
        ShowNetworks(now);

        NoPaired.Visibility = Ui.Show(now.Paired.Count == 0);
        var shown = string.Join("|", now.Paired.Select(device => $"{device.Id},{device.Name}"));
        if (shown == shownPaired) return;
        shownPaired = shown;
        PairedList.Fill(now.Paired.Select((device, place) => (UIElement)new Line
        {
            Title = device.Name, Glyph = "\uE71B", Warm = place % 2 == 1, End = Ui.Press("Remove", "TextButton", () => _ = Forget(device)),
        }));
    }

    /// <summary>Show what is set, unless a change by the user is still on its way.</summary>
    private void Match(ToggleSwitch toggle, bool on)
    {
        if (commands > 0 || toggle.IsOn == on) return;
        matching = true;
        toggle.IsOn = on;
        matching = false;
    }

    private void Match(ComboBox box, string tag)
    {
        if (commands > 0 || box.IsDropDownOpen) return;
        var wanted = box.Items.OfType<ComboBoxItem>().FirstOrDefault(item => (string)item.Tag == tag);
        if (ReferenceEquals(box.SelectedItem, wanted)) return;
        matching = true;
        box.SelectedItem = wanted;
        matching = false;
    }

    private static string? Picked(object box) => ((ComboBox)box).SelectedItem is ComboBoxItem item ? (string)item.Tag : null;

    private void Change(string command, bool on)
    {
        if (!matching) _ = Run(new() { ["do"] = command, ["on"] = on });
    }

    private void Set(string key, JsonNode? value)
    {
        if (!matching) _ = Run(new() { ["do"] = "set", ["key"] = key, ["value"] = value });
    }

    private void OnAutoAccept(object sender, RoutedEventArgs e) => Change("auto_accept", AutoAccept.IsOn);
    private void OnKeepHistory(object sender, RoutedEventArgs e) => Change("keep_history", KeepHistory.IsOn);
    private void OnLocalOnly(object sender, RoutedEventArgs e) => Change("local_only", LocalOnly.IsOn);
    private void OnAcceptAll(object sender, RoutedEventArgs e) => Set("accept_all", AcceptAll.IsOn);
    /// <summary>An empty PIN asks for a new one.</summary>
    private void OnAskPin(object sender, RoutedEventArgs e)
    {
        // Never replace a PIN that is already there.
        if (AskPin.IsOn != (status?.Pin is not null)) Set("pin", AskPin.IsOn ? "" : null);
    }

    private async void OnOwnPin(object sender, RoutedEventArgs e)
    {
        if (await AskText("PIN", "Save", status?.Pin ?? "", about: "4 to 32 characters. Leave it empty for a new one.") is { } pin) Set("pin", pin);
    }

    private async void OnRename(object sender, RoutedEventArgs e)
    {
        if (await AskText("Name", "Save", status?.Device ?? "", about: "Others see this name. Leave it empty for the usual one.") is { } name) Set("name", name);
    }

    private async void OnPort(object sender, RoutedEventArgs e)
    {
        var about = "For direct connections and web links. From 1024 to 65535, or empty to let the system choose. Changing it stops a running transfer.";
        if (await AskText("Port", "Save", $"{status?.OwnPort}", about: about) is not { } port) return;
        // 0 is not allowed either, so the answer explains what is.
        JsonNode? wanted = port == "" ? null : JsonValue.Create(int.TryParse(port, out var number) ? number : 0);
        Set("port", wanted);
    }

    private void OnRestart(object sender, RoutedEventArgs e) => _ = Run(new() { ["do"] = "restart" });

    // The network

    private async Task LoadNetworks()
    {
        if (await Load(Bridge.GetNetworks) is not { } found) return;
        networks = found;
        if (status is { } now) ShowNetworks(now);
    }

    private void ShowNetworks(Status now)
    {
        List<(string Id, string Name)> choices = [("", "Automatic"), .. networks.Select(card => (card.Id, $"{card.Name} ({card.Ip})"))];
        if (now.Network is { } own && choices.All(choice => choice.Id != own)) choices.Add((own, "Not connected"));
        var shown = string.Join("|", choices);
        if (shown != shownNetworks && !Network.IsDropDownOpen)
        {
            shownNetworks = shown;
            matching = true;
            Network.Items.Clear();
            foreach (var (id, name) in choices) Network.Items.Add(new ComboBoxItem { Content = name, Tag = id });
            matching = false;
        }
        Match(Network, now.Network ?? "");
    }

    private void OnNetwork(object sender, SelectionChangedEventArgs e)
    {
        if (Picked(sender) is { } id && id != (status?.Network ?? "")) Set("network", id);
    }

    private void OnSearchTime(object sender, SelectionChangedEventArgs e)
    {
        if (Picked(sender) is { } time && int.Parse(time) != status?.SearchMs) Set("search_ms", int.Parse(time));
    }

    // Light or dark

    private string ThemeFile => Path.Combine(data, "theme.txt");

    private void LoadTheme()
    {
        var chosen = "dark";
        try { if (File.Exists(ThemeFile)) chosen = File.ReadAllText(ThemeFile).Trim(); }
        catch (IOException) { }
        if (chosen is not ("light" or "system")) chosen = "dark";
        Match(Theme, chosen);
        ApplyTheme(chosen);
    }

    private void OnThemeChoice(object sender, SelectionChangedEventArgs e)
    {
        if (matching || Picked(sender) is not { } chosen) return;
        ApplyTheme(chosen);
        try
        {
            Directory.CreateDirectory(data);
            File.WriteAllText(ThemeFile, chosen);
        }
        catch (IOException error) { ShowError(error.Message); }
    }

    private void ApplyTheme(string chosen)
    {
        Root.RequestedTheme = chosen switch { "light" => ElementTheme.Light, "dark" => ElementTheme.Dark, _ => ElementTheme.Default };
        AppWindow.TitleBar.PreferredTheme = chosen switch
        {
            "light" => TitleBarTheme.Light, "dark" => TitleBarTheme.Dark, _ => TitleBarTheme.UseDefaultAppMode,
        };
    }

    /// <summary>What was colored by hand needs the other colors.</summary>
    private void OnTheme(FrameworkElement sender, object args) => Render();

    // Files, devices and help

    private async void OnSaveFolder(object sender, RoutedEventArgs e)
    {
        var picked = await new FolderPicker(AppWindow.Id).PickSingleFolderAsync();
        if (picked is not null) await Run(new() { ["do"] = "folder", ["path"] = picked.Path });
    }

    private void OnUseDownloads(object sender, RoutedEventArgs e) => _ = Run(new() { ["do"] = "folder", ["path"] = null });

    private async Task Forget(Device device)
    {
        if (await Dialog($"Remove {device.Name}?", "You’ll need a new code to pair again.", "Remove", "Cancel"))
            await Run(new() { ["do"] = "forget", ["id"] = device.Id });
    }

    private async void OnLink(object sender, RoutedEventArgs e) =>
        await Windows.System.Launcher.LaunchUriAsync(new Uri((string)((Button)sender).Tag));

    private async Task LoadHelp()
    {
        foreach (var page in await Load(Bridge.GetHelp) ?? [])
        {
            var sections = new StackPanel { Spacing = 14 };
            foreach (var section in page.Sections)
            {
                var words = new StackPanel { Spacing = 2 };
                words.Children.Add(new TextBlock { Text = section.Title, Style = Ui.Style("RowTitle") });
                words.Children.Add(new TextBlock { Text = section.Text, Style = Ui.Style("SecondText"), IsTextSelectionEnabled = true });
                sections.Children.Add(words);
            }
            Help.Children.Add(new Expander
            {
                Header = page.Title, Content = sections, CornerRadius = new(8),
                HorizontalAlignment = HorizontalAlignment.Stretch, HorizontalContentAlignment = HorizontalAlignment.Stretch,
            });
        }
    }
}
