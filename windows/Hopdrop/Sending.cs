using System.Text.Json.Nodes;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using Microsoft.Windows.Storage.Pickers;
using Windows.ApplicationModel.DataTransfer;
using Windows.Graphics.Imaging;

namespace Hopdrop;

/// <summary>The Send page: what to send, and to whom.</summary>
public sealed partial class MainWindow
{
    private List<string> files = [];
    private string text = "";
    /// <summary>The chosen devices, while sending to several.</summary>
    private HashSet<string>? several;
    /// <summary>What the cards show, so that they are only built again when it changed.</summary>
    private string shownDevices = "";

    private bool Choosing => files.Count > 0 || text != "";

    private void RenderSending(Status now)
    {
        SendTitle.Text = Choosing ? "Send to" : "Send";
        Kinds.Visibility = Ui.Show(!Choosing);
        Chosen.Visibility = Several.Visibility = Ui.Show(Choosing);
        Others.Visibility = Ui.Show(Choosing && several is null);
        Several.Content = several is null ? "Select" : "Done";
        SendSeveral.Visibility = Ui.Show(Choosing && several is not null && !now.Progress.Busy);
        SendSeveral.IsEnabled = several?.Count > 0;
        SendSeveral.Content = several?.Count switch
        {
            null or 0 => "Choose devices", 1 => "Send to 1 device", var count => $"Send to {count} devices",
        };

        List<Device> near = [.. now.Favorites, .. Without(now.Nearby, now.Favorites)];
        var elsewhere = now.LocalOnly ? [] : Without(now.Paired, near);
        NearTitle.Text = near.Count == 0 ? "Looking for devices" : "Nearby";
        Rescan.Visibility = Ui.Show(!now.Scanning);
        Scanning.Visibility = Ui.Show(now.Scanning);
        Search.Visibility = Ui.Show(near.Count == 0);
        // While nobody is near, the scene is larger and looks for them.
        (SendScene.Height, SendScene.Searching) = (near.Count == 0 ? 210 : 140, near.Count == 0);
        SearchScene.Visibility = Ui.Show(Choosing);
        Near.Visibility = Ui.Show(near.Count > 0);
        Elsewhere.Visibility = Ui.Show(elsewhere.Count > 0);

        bool Favorite(Device device) => now.Favorites.Any(known => known.Id == device.Id);
        var shown = $"{several is null}|" + string.Join("|", near.Concat(elsewhere).Select(d => $"{d.Id},{d.Name},{d.Shape},{d.Model},{Favorite(d)}"))
            + $"|{near.Count}";
        if (shown == shownDevices) return;
        shownDevices = shown;
        Near.Children.Clear();
        Far.Children.Clear();
        foreach (var device in near) Near.Children.Add(Card(device, Favorite(device)));
        if (near.Count > 0) Near.Children.Add(Ui.AddressCard(() => _ = EnterAddress()));
        foreach (var device in elsewhere) Far.Children.Add(Card(device, false));
    }

    private static List<Device> Without(List<Device> devices, List<Device> known) =>
        [.. devices.Where(device => known.All(k => k.Id != device.Id))];

    private DeviceCard Card(Device device, bool favorite)
    {
        var card = new DeviceCard(device, favorite, several?.Contains(device.Id));
        card.Click += (_, _) =>
        {
            if (several is not null)
            {
                if (!several.Remove(device.Id)) several.Add(device.Id);
                card.Choose(several.Contains(device.Id));
                Render();
            }
            else if (Choosing) Send(device.Id);
            else ShowMenu(device, card);
        };
        return card;
    }

    /// <summary>What to send to this device, or to do with it.</summary>
    private void ShowMenu(Device device, FrameworkElement at)
    {
        var menu = new MenuFlyout();
        void Add(string label, string glyph, Func<Device?, Task> pick)
        {
            var item = new MenuFlyoutItem { Text = label, Icon = new FontIcon { Glyph = glyph } };
            item.Click += async (_, _) => await pick(device);
            menu.Items.Add(item);
        }
        Add("Send files", "\uE8A5", PickFiles);
        Add("Send folder", "\uE8B7", PickFolder);
        Add("Send text", "\uE8E4", WriteText);
        Add("Send from clipboard", "\uE77F", Paste);
        menu.Items.Add(new MenuFlyoutSeparator());
        if (status!.Favorites.Any(favorite => favorite.Id == device.Id))
        {
            Add("Rename", "\uE8AC", _ => Rename(device));
            Add("Remove from favorites", "\uE8D9", _ => SetFavorite(device, false));
        }
        else Add("Add to favorites", "\uE734", _ => SetFavorite(device, true));
        menu.ShowAt(at);
    }

    // Choosing what to send. With a device it goes straight there.

    private void Choose(List<string> paths, string words, Device? device)
    {
        if (paths.Count == 0 && words == "") return;
        files = [.. files.Union(paths)];
        if (words != "") text = text == "" ? words : $"{text}\n{words}";
        ShowChosen();
        if (device is not null) Send(device.Id);
        Render();
    }

    private void ClearChoice()
    {
        files = [];
        text = "";
        several = null;
    }

    private void ShowChosen()
    {
        List<Item> items = [.. files.Select(path => new Item(Path.GetFileName(path), path))];
        if (text != "") items.Add(new(text, null));
        ChosenList.Fill(items.Select((item, place) =>
        {
            var remove = new Button { Style = Ui.Style("FlatButton"), Content = new FontIcon { Glyph = "\uE711", FontSize = 12 } };
            AutomationProperties.SetName(remove, $"Remove {item.Name}");
            remove.Click += (_, _) => Remove(item);
            // A long text would push everything else away.
            var name = item.Name.Length > 200 ? item.Name[..200] + "…" : item.Name;
            return (UIElement)new Line { Title = name, Glyph = item.Glyph, Warm = place % 2 == 1, End = remove };
        }));
    }

    private void Remove(Item item)
    {
        if (item.Path is null) text = "";
        else files.Remove(item.Path);
        if (Choosing) ShowChosen();
        else ClearChoice();
        Render();
    }

    private void Send(string target) => Send(new JsonObject { ["target"] = target });

    private void Send(JsonObject command)
    {
        var picks = new JsonArray([.. files.Select(path => (JsonNode)new JsonObject { ["path"] = path })]);
        var words = text;
        ClearChoice();
        CloseResult();
        (command["do"], command["files"], command["text"]) = ("send", picks, words);
        _ = Run(command);
    }

    private async Task PickFiles(Device? device)
    {
        var picked = await new FileOpenPicker(AppWindow.Id).PickMultipleFilesAsync();
        Choose([.. picked.Select(file => file.Path)], "", device);
    }

    private async Task PickFolder(Device? device)
    {
        var picked = await new FolderPicker(AppWindow.Id).PickSingleFolderAsync();
        if (picked is not null) Choose([picked.Path], "", device);
    }

    private async Task WriteText(Device? device)
    {
        var box = new TextBox { AcceptsReturn = true, TextWrapping = TextWrapping.Wrap, Height = 140, PlaceholderText = "Text or link" };
        if (await Dialog("Send text", box, "Next", "Cancel")) Choose([], box.Text, device);
    }

    private async Task Paste(Device? device)
    {
        var board = Clipboard.GetContent();
        if (board.Contains(StandardDataFormats.StorageItems))
        {
            var items = await board.GetStorageItemsAsync();
            Choose([.. items.Select(item => item.Path).Where(path => path != "")], "", device);
        }
        else if (board.Contains(StandardDataFormats.Text)) Choose([], await board.GetTextAsync(), device);
        else if (board.Contains(StandardDataFormats.Bitmap))
        {
            var folder = Directory.CreateTempSubdirectory("hopdrop").FullName;
            var path = Path.Combine(folder, "Pasted image.png");
            using var source = await (await board.GetBitmapAsync()).OpenReadAsync();
            var decoder = await BitmapDecoder.CreateAsync(source);
            using (var file = File.Create(path))
            using (var target = file.AsRandomAccessStream())
            {
                var encoder = await BitmapEncoder.CreateAsync(BitmapEncoder.PngEncoderId, target);
                encoder.SetSoftwareBitmap(await decoder.GetSoftwareBitmapAsync());
                await encoder.FlushAsync();
            }
            Choose([path], "", device);
        }
        else ShowError("There is nothing on the clipboard that can be sent.");
    }

    // Sending to several devices

    private void OnSeveral(object sender, RoutedEventArgs e)
    {
        several = several is null ? [] : null;
        Render();
    }

    private void OnSendSeveral(object sender, RoutedEventArgs e)
    {
        if (several is { Count: > 0 } chosen)
            Send(new JsonObject { ["targets"] = new JsonArray([.. chosen.Select(id => (JsonNode)id)]) });
    }

    // Finding devices

    private void OnRescan(object sender, RoutedEventArgs e) => _ = Run(new() { ["do"] = "rescan" });

    private void OnAddress(object sender, RoutedEventArgs e) => _ = EnterAddress();

    private async Task EnterAddress()
    {
        if (await AskText("Enter an address", "Find", hint: "Such as 192.168.1.20, or just 20") is { Length: > 0 } address)
            await Run(new() { ["do"] = "find", ["address"] = address });
    }

    private Task SetFavorite(Device device, bool on, string? name = null)
    {
        var command = new JsonObject { ["do"] = "favorite", ["id"] = device.Id, ["on"] = on };
        if (name is not null) command["name"] = name;
        return Run(command);
    }

    private async Task Rename(Device device)
    {
        if (await AskText("Rename favorite", "Save", device.Name) is { Length: > 0 } name) await SetFavorite(device, true, name);
    }

    private async void OnPaste(object sender, RoutedEventArgs e) => await Paste(null);
    private async void OnFiles(object sender, RoutedEventArgs e) => await PickFiles(null);
    private async void OnFolder(object sender, RoutedEventArgs e) => await PickFolder(null);
    private async void OnText(object sender, RoutedEventArgs e) => await WriteText(null);

    private void OnDragOver(object sender, DragEventArgs e)
    {
        var ready = status is { Progress.Busy: false } && e.DataView.Contains(StandardDataFormats.StorageItems);
        e.AcceptedOperation = ready ? DataPackageOperation.Copy : DataPackageOperation.None;
    }

    private async void OnDrop(object sender, DragEventArgs e)
    {
        var items = await e.DataView.GetStorageItemsAsync();
        Choose([.. items.Select(item => item.Path).Where(path => path != "")], "", null);
    }

    private void OnShowCode(object sender, RoutedEventArgs e) => Send("code");

    private async void OnShareLink(object sender, RoutedEventArgs e)
    {
        if (await AskLink("Share a web link", "Anyone with the link can download this in a browser on this network.", "Share") is not { } link) return;
        link["target"] = "link";
        Send(link);
    }

    /// <summary>Who may use a web link, and how. Null if the user gave up.</summary>
    private async Task<JsonObject?> AskLink(string title, string about, string yes)
    {
        ToggleSwitch Switch(string label, bool on = false)
        {
            var one = new ToggleSwitch { IsOn = on, Style = Ui.Style("Switch") };
            AutomationProperties.SetName(one, label);
            return one;
        }
        var (needsPin, ask, secure) = (Switch("Require a PIN", true), Switch("Ask me about each visitor"), Switch("Encrypt"));
        var pin = new TextBox { PlaceholderText = "Your own PIN, or empty to have one chosen", Margin = new(12, 0, 12, 0) };
        AutomationProperties.SetName(pin, "Your own PIN");
        var rows = new StackPanel();
        rows.Children.Add(new TextBlock { Text = about, Style = Ui.Style("SecondText"), Margin = new(12, 0, 12, 8) });
        rows.Children.Add(new Line { Title = "Require a PIN", End = needsPin });
        rows.Children.Add(pin);
        rows.Children.Add(new Line { Title = "Ask me about each visitor", End = ask });
        rows.Children.Add(new Line
        {
            Title = "Encrypt", End = secure,
            Detail = "Without this, others on the network could read along. With it, browsers warn first, because they don’t know this PC’s certificate.",
        });
        var agreed = await Dialog(title, rows, yes, "Cancel", dialog =>
        {
            void Update()
            {
                pin.Visibility = Ui.Show(needsPin.IsOn);
                dialog.IsPrimaryButtonEnabled = !needsPin.IsOn || pin.Text.Trim().Length is 0 or (>= 4 and <= 32);
            }
            needsPin.Toggled += (_, _) => Update();
            pin.TextChanged += (_, _) => Update();
        });
        if (!agreed) return null;
        return new() { ["pin"] = needsPin.IsOn ? pin.Text.Trim() : null, ["ask"] = ask.IsOn, ["https"] = secure.IsOn };
    }
}
