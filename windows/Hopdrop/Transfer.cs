using System.Runtime.InteropServices.WindowsRuntime;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media.Imaging;
using QRCoder;
using Windows.Storage.Streams;

namespace Hopdrop;

/// <summary>What shows while something is sent or received.</summary>
public sealed partial class MainWindow
{
    private string shownCode = "";
    private string shownArrivals = "";
    private long lastBytes;
    private DateTime lastTime = DateTime.UtcNow;

    private void RenderTransfer(Status now)
    {
        var p = now.Progress;
        var seconds = (DateTime.UtcNow - lastTime).TotalSeconds;
        var speed = seconds > 0 ? (long)Math.Max(0, (p.Bytes - lastBytes) / seconds) : 0;
        (lastBytes, lastTime) = (p.Bytes, DateTime.UtcNow);

        var code = p.State == "waiting" ? now.Code : "";
        CodeCard.Visibility = CopyCode.Visibility = Ui.Show(code != "");
        Way.Visibility = Ui.Show(code == "");
        var moving = code == "" && p.State == "transferring" && p.Size > 0;
        Readings.Visibility = Ui.Show(moving);
        LinkPin.Visibility = Ui.Show(code != "" && now.Link?.Pin is not null);
        LinkPin.Text = $"PIN {now.Link?.Pin}";
        ShowArrivals(now);
        if (code != "")
        {
            var link = code.StartsWith("http");
            Heading.Text = !link ? "Scan with Hopdrop"
                : now.Link?.Arrived is not null ? "Open this link to send to this PC" : "Open this link in a browser";
            Details.Text = !link ? "This also pairs the two devices."
                : code + "\n" + (now.Link?.Secure == true
                    ? "The browser warns about the certificate first. Continue if the address matches."
                    : "The other device must be on this network.");
            if (code == shownCode) return;
            shownCode = code;
            CopyCode.Content = link ? "Copy link" : "Copy code";
            _ = DrawCode(code);
            return;
        }
        (Way.From, Way.To) = p.Sending ? (now.Kind, ShapeOf(p.Peer)) : (ShapeOf(p.Peer), now.Kind);
        Way.Fraction = moving ? (double)p.Bytes / p.Size : null;
        Heading.Text = p.State switch
        {
            "preparing" => "Reading files",
            "waiting" => "Waiting for them to accept",
            "connecting" => "Connecting",
            "reconnecting" => "Connection lost, resuming",
            _ => p.Title,
        };
        List<string> lines = [];
        if (p.Peer != "") lines.Add((p.Sending ? "To " : "From ") + p.Peer);
        if (moving)
        {
            SpeedText.Text = $"{Human(speed)}/s";
            AmountText.Text = $"{Human(p.Bytes)} of {Human(p.Size)}";
            LeftText.Text = speed > 0 ? $"{TimeSpan.FromSeconds((p.Size - p.Bytes) / speed + 1):g} left" : "–";
            RouteText.Text = p.Route switch { "direct" => "Direct connection", "relay" => "Through a relay", _ => "" };
            if (p.ResumedFrom > 0) lines.Add($"Resumed from {Human(p.ResumedFrom)}");
        }
        Details.Text = string.Join("\n", lines);
    }

    /// <summary>What another device looks like, if we know it.</summary>
    private string ShapeOf(string name) =>
        (status is { } now ? now.Nearby.Concat(now.Favorites).Concat(now.Paired).FirstOrDefault(device => device.Name == name) : null)?.Shape
        ?? new Device { Name = name }.Shape;

    /// <summary>How each of several devices is doing, or what browsers sent so far.</summary>
    private void ShowArrivals(Status now)
    {
        List<(string Title, string Detail, string Glyph, string? Copy)> rows = [.. now.Progress.Recipients.Select(recipient => (recipient.Name, recipient.State switch
        {
            "connecting" => "Connecting", "transferring" => "Sending", "reconnecting" => "Resuming",
            "done" => "Sent", "failed" => "Not sent", _ => "Waiting",
        }, "\uE977", (string?)null))];
        if (now.Link?.Incoming is { } incoming)
            rows.Add((incoming.Title, $"{Human(incoming.Bytes)} of {Human(incoming.Size)}", "\uE896", null));
        foreach (var one in now.Link?.Arrived ?? []) rows.Add((one.Text ?? one.Title, one.Peer, one.Text is null ? "\uE73E" : "\uE8E4", one.Text));
        Arrivals.Visibility = Ui.Show(rows.Count > 0);
        var shown = string.Join("|", rows);
        if (shown == shownArrivals) return;
        shownArrivals = shown;
        ArrivalList.Fill(rows.Select((row, place) => (UIElement)new Line
        {
            Title = row.Title, Detail = row.Detail, Glyph = row.Glyph, Warm = place % 2 == 1,
            End = row.Copy is { } words ? Ui.Press("Copy", "TextButton", () => Copy(words)) : null,
        }));
    }

    private async Task DrawCode(string code)
    {
        using var data = QRCodeGenerator.GenerateQrCode(code, QRCodeGenerator.ECCLevel.L);
        var png = new PngByteQRCode(data).GetGraphic(8);
        using var stream = new InMemoryRandomAccessStream();
        await stream.WriteAsync(png.AsBuffer());
        stream.Seek(0);
        var image = new BitmapImage();
        await image.SetSourceAsync(stream);
        CodeImage.Source = image;
    }

    private void OnCopyCode(object sender, RoutedEventArgs e)
    {
        Copy(shownCode);
        CopyCode.Content = "Copied";
    }

    private void OnStop(object sender, RoutedEventArgs e) => _ = Run(new() { ["do"] = "cancel" });
}
