using System.Runtime.InteropServices;
using Microsoft.UI.Xaml;

namespace Hopdrop;

public partial class App : Application
{
    private Window? window;

    public App()
    {
        AppDomain.CurrentDomain.UnhandledException += (_, args) => Note(args.ExceptionObject);
        UnhandledException += (_, args) =>
        {
            Note(args.Exception);
            // Once the window is there, one mistake need not close it. Without one, nobody would see anything.
            if (window is null) Fail(args.Exception);
            else args.Handled = true;
        };
        try { InitializeComponent(); }
        catch (Exception error) { Fail(error); }
    }

    protected override void OnLaunched(LaunchActivatedEventArgs args)
    {
        try
        {
            var opening = new MainWindow();
            opening.Activate();
            window = opening;
        }
        catch (Exception error) { Fail(error); }
    }

    private static string Place => Path.Combine(
        Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Hopdrop", "error.txt");

    /// <summary>Keeps the reason, for a report.</summary>
    private static void Note(object error)
    {
        try
        {
            Directory.CreateDirectory(Path.GetDirectoryName(Place)!);
            File.WriteAllText(Place, $"{DateTime.Now:u} Hopdrop {typeof(App).Assembly.GetName().Version}, {Environment.OSVersion}\n{error}\n");
        }
        catch (Exception problem) when (problem is IOException or UnauthorizedAccessException) { }
    }

    /// <summary>Says why there is no window. Windows' own box works even if ours cannot be drawn.</summary>
    private static void Fail(Exception error)
    {
        Note(error);
        MessageBox(0, $"{error.Message}\n\nThe details are in {Place}", "Hopdrop could not start", 0x10);
        Environment.Exit(1);
    }

    [DllImport("user32", EntryPoint = "MessageBoxW", CharSet = CharSet.Unicode)]
    private static extern int MessageBox(nint owner, string text, string title, uint kind);
}
