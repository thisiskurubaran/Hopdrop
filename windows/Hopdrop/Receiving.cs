using System.Text.Json.Nodes;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;

namespace Hopdrop;

/// <summary>The Receive page, and the questions that others make us ask.</summary>
public sealed partial class MainWindow
{
    private ulong askedAbout;
    private ulong askedAboutVisitor;
    private ulong askedAboutPin;
    /// <summary>The open question, and whether the other side still waits for the answer.</summary>
    private (ContentDialog Dialog, Func<Status, bool> Waits)? asking;

    private void RenderReceiving(Status now)
    {
        var on = !now.Hidden;
        Halo.On = on;
        Light.Background = Draw.Color(Root, on ? "Amber" : "Off");
        VisibleText.Text = on ? "Visible to nearby devices" : "Receiving is off";
        Match(Receiving, on);
        Match(ReceivingToo, on);
        Rule.Visibility = Ui.Show(on);
        Rule.Text = now.AcceptAll ? "Everyone nearby can send to you without asking."
            : now.AutoAccept ? "Paired devices and favorites can send to you without asking."
            : "You’re always asked before anything is received.";
        Fetch.Visibility = Ui.Show(now.Paired.Count > 0);
        if (now.Paired.Count > 0) FetchLine.Title = $"Get files from {now.Paired[0].Name}";
    }

    private void OnReceiving(object sender, RoutedEventArgs e) => Set("hidden", !((ToggleSwitch)sender).IsOn);

    private async void OnReceive(object sender, RoutedEventArgs e)
    {
        if (await AskText("Receive with a code", "Receive", hint: "Paste a code") is { Length: > 0 } code) await FetchFrom(code);
    }

    private void OnFetchLast(object sender, RoutedEventArgs e) => _ = FetchFrom("");

    private Task FetchFrom(string code)
    {
        CloseResult();
        return Run(new() { ["do"] = "receive", ["code"] = code });
    }

    private async void OnInbox(object sender, RoutedEventArgs e)
    {
        var about = "Anyone with the link can send files and text to this PC from a browser on this network.";
        if (await AskLink("Receive through a link", about, "Open link") is not { } link) return;
        CloseResult();
        link["do"] = "inbox";
        await Run(link);
    }

    // What was received

    private void ShowHistory(List<Received> received)
    {
        NoHistory.Visibility = Ui.Show(received.Count == 0);
        ClearHistory.Visibility = Ui.Show(received.Count > 0);
        HistoryList.Fill(received.Select((entry, place) =>
        {
            var size = entry.Size > 0 ? " · " + Human(entry.Size) : "";
            var words = entry.Heading.Length > 200 ? entry.Heading[..200] + "…" : entry.Heading;
            var line = new Line
            {
                Title = words, Glyph = entry.Glyph, Warm = place % 2 == 1, End = Ui.More,
                Detail = $"{entry.Peer} · {DateTimeOffset.FromUnixTimeSeconds(entry.Time).LocalDateTime:g}{size}",
            };
            return (UIElement)Ui.Row(line, row => ShowMenu(entry, row));
        }));
    }

    private void ShowMenu(Received entry, FrameworkElement at)
    {
        var menu = new MenuFlyout();
        void Add(string label, Action action)
        {
            var item = new MenuFlyoutItem { Text = label };
            item.Click += (_, _) => action();
            menu.Items.Add(item);
        }
        if (entry.Text is { } words) Add("Copy text", () => Copy(words));
        if (entry.Saved.FirstOrDefault(Path.Exists) is { } path) Add("Show in folder", () => ShowInFolder(path));
        Add("Remove from list", () => _ = Run(new() { ["do"] = "forget_history", ["id"] = entry.Id }));
        menu.ShowAt(at);
    }

    private async void OnClearHistory(object sender, RoutedEventArgs e)
    {
        if (await Dialog("Clear the list?", "The files stay where they are.", "Clear", "Cancel"))
            await Run(new() { ["do"] = "forget_history", ["id"] = null });
    }

    // Questions

    private void AskWhatIsNeeded(Status now)
    {
        var visitor = now.Link?.Visitors.FirstOrDefault();
        if (visitor is null) askedAboutVisitor = 0;
        if (dialogOpen)
        {
            // The other side gave up, so its question goes away too.
            if (asking is { } open && !open.Waits(now)) open.Dialog.Hide();
        }
        else if (now.Invite is { } invite && invite.Id != askedAbout) _ = Ask(invite);
        else if (now.PinQuestion is { } question && question.Id != askedAboutPin) _ = Ask(question);
        else if (visitor is not null && visitor.Id != askedAboutVisitor) _ = Ask(visitor);
    }

    private async Task Ask(Visitor visitor)
    {
        askedAboutVisitor = visitor.Id;
        Activate();
        var allow = await Dialog($"{visitor.Name} opened the link", "Let this visitor see what you share?", "Allow", "Don’t allow");
        await Run(new() { ["do"] = "answer_visitor", ["id"] = visitor.Id, ["accept"] = allow });
    }

    private async Task Ask(PinQuestion question)
    {
        askedAboutPin = question.Id;
        var pin = new PasswordBox();
        AutomationProperties.SetName(pin, "PIN");
        var content = new StackPanel { Spacing = 12 };
        content.Children.Add(new TextBlock { Text = $"{question.Peer} asks for the PIN shown in its Hopdrop settings.", Style = Ui.Style("SecondText") });
        content.Children.Add(pin);
        var given = await Dialog(question.Wrong ? "Wrong PIN" : "PIN needed", content, "Send", "Cancel",
            dialog => asking = (dialog, now => now.PinQuestion?.Id == question.Id));
        asking = null;
        if (status?.PinQuestion?.Id == question.Id)
            await Run(new() { ["do"] = "pin", ["pin"] = given ? pin.Password.Trim() : null });
    }

    private async Task Ask(Invite invite)
    {
        askedAbout = invite.Id;
        Activate();
        var summary = invite.Summary;
        var title = $"{invite.Peer} wants to send {(summary.IsText ? "text" : "files")}";
        var content = new StackPanel { Spacing = 12 };
        content.Children.Add(new Journey { From = ShapeOf(invite.Peer), To = status?.Kind ?? "laptop" });
        if (!summary.IsText)
        {
            content.Children.Add(new TextBlock
            {
                Text = summary.Title, Style = Ui.Style("RowTitle"), TextAlignment = TextAlignment.Center,
            });
            content.Children.Add(new TextBlock
            {
                Text = $"{summary.Files} {(summary.Files == 1 ? "file" : "files")}, {Human(summary.Size)}",
                Style = Ui.Style("SecondText"), TextAlignment = TextAlignment.Center,
            });
        }
        if (!invite.Paired) content.Children.Add(new TextBlock
        {
            Text = "You haven’t paired with this device. Accept only if you expect this.",
            Style = Ui.Style("SecondText"), TextAlignment = TextAlignment.Center,
        });
        List<(CheckBox Wanted, TextBox Name)> rows = [];
        if (invite.Files.Count > 0) content.Children.Add(FileChoice(invite, rows));
        var accept = await Dialog(title, content, "Accept", "Decline", dialog =>
        {
            asking = (dialog, now => now.Invite?.Id == invite.Id);
            void Update()
            {
                var wanted = rows.Count(row => row.Wanted.IsChecked == true);
                dialog.IsPrimaryButtonEnabled = rows.Count == 0 || wanted > 0;
                dialog.PrimaryButtonText = wanted == rows.Count ? "Accept" : $"Accept {wanted} {(wanted == 1 ? "file" : "files")}";
            }
            foreach (var (wanted, _) in rows) wanted.Click += (_, _) => Update();
        });
        asking = null;
        if (status?.Invite?.Id != invite.Id) return;
        if (accept) CloseResult();
        var command = new JsonObject { ["do"] = "answer", ["id"] = invite.Id, ["accept"] = accept };
        // Nothing special means everything, which also covers lists too long to send.
        if (rows.Where((row, i) => row.Wanted.IsChecked != true || row.Name.Text != invite.Files[i].Name).Any())
        {
            var picks = new JsonArray();
            for (var i = 0; i < rows.Count; i++)
                if (rows[i].Wanted.IsChecked == true)
                    picks.Add((JsonNode)new JsonObject { ["index"] = i, ["name"] = rows[i].Name.Text });
            command["picks"] = picks;
        }
        await Run(command);
    }

    /// <summary>A row for each file, to leave it out or give it another name.</summary>
    private static Expander FileChoice(Invite invite, List<(CheckBox, TextBox)> rows)
    {
        var list = new StackPanel { Spacing = 8 };
        foreach (var file in invite.Files)
        {
            var row = new Grid { ColumnSpacing = 8 };
            row.ColumnDefinitions.Add(new() { Width = GridLength.Auto });
            row.ColumnDefinitions.Add(new() { Width = new(1, GridUnitType.Star) });
            row.ColumnDefinitions.Add(new() { Width = GridLength.Auto });
            var wanted = new CheckBox { IsChecked = true, MinWidth = 0 };
            var name = new TextBox { Text = file.Name };
            var size = new TextBlock { Text = Human(file.Size), Style = Ui.Style("SmallText"), VerticalAlignment = VerticalAlignment.Center };
            AutomationProperties.SetName(wanted, $"Receive {file.Path}");
            AutomationProperties.SetName(name, $"New name for {file.Path}");
            ToolTipService.SetToolTip(name, file.Path);
            Grid.SetColumn(name, 1);
            Grid.SetColumn(size, 2);
            row.Children.Add(wanted);
            row.Children.Add(name);
            row.Children.Add(size);
            list.Children.Add(row);
            rows.Add((wanted, name));
        }
        return new Expander
        {
            Header = invite.Files.Count == 1 ? "Rename" : "Choose or rename files",
            HorizontalAlignment = HorizontalAlignment.Stretch,
            HorizontalContentAlignment = HorizontalAlignment.Stretch,
            Content = new ScrollViewer { MaxHeight = 280, Content = list },
        };
    }
}
