using System.Runtime.InteropServices;
using System.Text.Json.Nodes;
using Microsoft.UI.Dispatching;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using Windows.ApplicationModel.DataTransfer;
using Windows.System.Power;

namespace Hopdrop;

/// <summary>The window: talking to Rust, and which page shows. The pages are in the
/// other files of this class.</summary>
public sealed partial class MainWindow : Window
{
    private readonly DispatcherQueueTimer timer;
    /// <summary>Native calls may block, so they run one at a time off the UI thread.</summary>
    private readonly SemaphoreSlim turn = new(1);
    /// <summary>Commands under way. Until they are done, the status is not the latest.</summary>
    private int commands;
    private readonly string data = Path.Combine(
        Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Hopdrop");

    private Status? status;
    /// <summary>Send, Receive or Settings.</summary>
    private string area = "Send";
    private bool wasBusy;
    private ulong shownHistory;
    private string closedResult = "";
    private bool polling;

    public MainWindow()
    {
        InitializeComponent();
        ExtendsContentIntoTitleBar = true;
        SetTitleBar(AppTitleBar);
        AppWindow.SetIcon(Path.Combine(AppContext.BaseDirectory, "Assets", "Hopdrop.ico"));
        var scale = GetDpiForWindow(WinRT.Interop.WindowNative.GetWindowHandle(this)) / 96.0;
        AppWindow.Resize(new((int)(1000 * scale), (int)(760 * scale)));
        About.Detail = $"Version {typeof(App).Assembly.GetName().Version?.ToString(2)}";
        VisibilityChanged += (_, args) => Motion.WindowHidden = !args.Visible;
        LoadTheme();

        timer = DispatcherQueue.CreateTimer();
        timer.Interval = TimeSpan.FromMilliseconds(400);
        timer.Tick += async (_, _) => await Poll();
        _ = Start();
    }

    private async Task Start()
    {
        await Run(new()
        {
            ["do"] = "start", ["data"] = data, ["device"] = Environment.MachineName,
            ["folder"] = SHGetKnownFolderPath(new("374DE290-123F-4565-9164-39C4925E467B"), 0, 0),
            ["kind"] = PowerManager.BatteryStatus == BatteryStatus.NotPresent ? "desktop" : "laptop",
        });
        await LoadHelp();
        timer.Start();
    }

    // Talking to Rust

    private async Task Run(JsonObject command)
    {
        commands++;
        await turn.WaitAsync();
        try { await Task.Run(() => Bridge.Run(command)); }
        catch (Exception error) { ShowError(error.Message); }
        finally { turn.Release(); commands--; }
    }

    /// <summary>Ask for something, or show why that failed.</summary>
    private async Task<T?> Load<T>(Func<T> ask) where T : class
    {
        await turn.WaitAsync();
        try { return await Task.Run(ask); }
        catch (Exception error) { ShowError(error.Message); return null; }
        finally { turn.Release(); }
    }

    private async Task Poll()
    {
        if (polling) return;
        polling = true;
        var latest = await Load(() => Bridge.GetStatus()!);
        polling = false;
        if (latest is null) return;
        status = latest;
        Render();
        if (latest.History == shownHistory) return;
        shownHistory = latest.History;
        if (await Load(Bridge.GetHistory) is { } received) ShowHistory(received);
    }

    private void ShowError(string message)
    {
        Starting.Visibility = Visibility.Collapsed;
        if (Transfer.Visibility == Visibility.Collapsed) Pages.Visibility = Visibility.Visible;
        ShowResult(InfoBarSeverity.Error, "Something went wrong", message, null);
        closedResult = Key(status?.Progress);
    }

    // Showing it

    private void Render()
    {
        if (status is not { } now) return;
        var busy = now.Progress.Busy;
        // Afterwards, show the page that has the result.
        if (busy && !wasBusy) GoTo(now.Progress.Sending ? "Send" : "Receive");
        else if (Choosing) GoTo("Send");
        wasBusy = busy;

        Starting.Visibility = Visibility.Collapsed;
        Pages.Visibility = Ui.Show(!busy);
        Transfer.Visibility = Stop.Visibility = Ui.Show(busy);
        SendPage.Visibility = Ui.Show(area == "Send");
        ReceivePage.Visibility = Ui.Show(area == "Receive");
        SettingsPage.Visibility = Ui.Show(area == "Settings");
        Areas.IsPaneVisible = !busy && !Choosing;
        AppTitleBar.IsBackButtonVisible = !busy && Choosing;

        MyName.Text = MyNameToo.Text = MyNameThree.Text = now.Device;
        RenderSending(now);
        RenderReceiving(now);
        RenderSettings(now);
        if (busy) RenderTransfer(now);
        else RenderResult(now.Progress);
        AskWhatIsNeeded(now);
    }

    private void GoTo(string page)
    {
        if (area == page) return;
        area = page;
        Areas.SelectedItem = page == "Settings" ? Areas.SettingsItem
            : Areas.MenuItems.OfType<NavigationViewItem>().First(item => (string)item.Tag == page);
    }

    private void OnArea(NavigationView sender, NavigationViewSelectionChangedEventArgs args)
    {
        area = args.IsSettingsSelected ? "Settings" : (args.SelectedItem as NavigationViewItem)?.Tag as string ?? area;
        // The first selection comes while the window is still being built.
        if (status is null) return;
        Pages.ChangeView(null, 0, null, true);
        Render();
        if (area == "Settings") _ = LoadNetworks();
    }

    private void OnBack(TitleBar sender, object args)
    {
        ClearChoice();
        Render();
    }

    private static string Key(Progress? p) => p is null ? "" : $"{p.State}|{p.Title}|{p.Message}|{p.Bytes}|{p.Text}";

    private void RenderResult(Progress p)
    {
        shownCode = "";
        if (!p.Finished || Key(p) == closedResult) return;
        if (p.State == "failed") ShowResult(InfoBarSeverity.Warning, "Not finished", p.Message, null);
        else ShowResult(InfoBarSeverity.Success, p.Sending ? "Sent" : "Received",
            p.Message != "" ? $"Not everyone got it. {p.Message}" : p.Text ?? p.Title,
            p.Text is not null ? "Copy text" : p.Saved.Count > 0 ? "Show in folder" : null);
    }

    private void ShowResult(InfoBarSeverity severity, string title, string message, string? action)
    {
        (Result.Severity, Result.Title, Result.Message) = (severity, title, message);
        ResultAction.Content = action;
        ResultAction.Visibility = Ui.Show(action is not null);
        Result.IsOpen = true;
    }

    private static string Human(long bytes)
    {
        string[] units = ["bytes", "KB", "MB", "GB", "TB"];
        double size = bytes;
        var unit = 0;
        while (size >= 1000 && unit < units.Length - 1) { size /= 1000; unit++; }
        return unit == 0 ? $"{bytes} bytes" : $"{size:0.0} {units[unit]}";
    }

    // Dialogs

    private bool dialogOpen;

    /// <summary>Only one dialog may be open at a time.</summary>
    private async Task<bool> Dialog(string title, object content, string yes, string no, Action<ContentDialog>? prepare = null)
    {
        if (dialogOpen) return false;
        dialogOpen = true;
        try
        {
            var dialog = new ContentDialog
            {
                XamlRoot = Root.XamlRoot, RequestedTheme = Root.ActualTheme, Style = Ui.Style("DefaultContentDialogStyle"),
                CornerRadius = new(12), Title = title, PrimaryButtonText = yes, CloseButtonText = no,
                DefaultButton = ContentDialogButton.Primary,
                Content = content is string words ? new TextBlock { Text = words, Style = Ui.Style("PlainText") } : content,
            };
            prepare?.Invoke(dialog);
            return await dialog.ShowAsync() == ContentDialogResult.Primary;
        }
        finally { dialogOpen = false; }
    }

    /// <summary>A text that the user may change, or null if they gave up.</summary>
    private async Task<string?> AskText(string title, string yes, string text = "", string hint = "", string about = "")
    {
        var box = new TextBox { Text = text, PlaceholderText = hint };
        AutomationProperties.SetName(box, title);
        box.SelectAll();
        var content = new StackPanel { Spacing = 12 };
        if (about != "") content.Children.Add(new TextBlock { Text = about, Style = Ui.Style("SecondText") });
        content.Children.Add(box);
        return await Dialog(title, content, yes, "Cancel") ? box.Text.Trim() : null;
    }

    private void CloseResult()
    {
        closedResult = Key(status?.Progress);
        Result.IsOpen = false;
    }

    private void OnCloseResult(InfoBar sender, object args) => CloseResult();

    private void OnResultAction(object sender, RoutedEventArgs e)
    {
        if (status?.Progress is not { } p) return;
        if (p.Text is not null) Copy(p.Text);
        else if (p.Saved.Count > 0)
            ShowInFolder(p.Saved[0]);
    }

    private static void Copy(string words)
    {
        var package = new DataPackage();
        package.SetText(words);
        Clipboard.SetContent(package);
    }

    private static void ShowInFolder(string path) =>
        System.Diagnostics.Process.Start("explorer.exe", $"/select,\"{path}\"");

    [DllImport("user32")]
    private static extern uint GetDpiForWindow(nint window);

    [DllImport("shell32", CharSet = CharSet.Unicode, PreserveSig = false)]
    private static extern string SHGetKnownFolderPath([MarshalAs(UnmanagedType.LPStruct)] Guid folder, uint flags, nint token);
}
