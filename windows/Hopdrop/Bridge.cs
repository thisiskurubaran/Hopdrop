using System.Runtime.InteropServices;
using System.Text.Json;
using System.Text.Json.Nodes;

namespace Hopdrop;

/// <summary>The Rust side: a JSON command in, JSON back. See bridge/src/app.rs.</summary>
public static class Bridge
{
    [DllImport("hopdrop_native", EntryPoint = "hopdrop_call", ExactSpelling = true)]
    private static extern nint Call([MarshalAs(UnmanagedType.LPUTF8Str)] string command);

    [DllImport("hopdrop_native", EntryPoint = "hopdrop_free", ExactSpelling = true)]
    private static extern void Free(nint text);

    private static readonly JsonSerializerOptions Names =
        new() { PropertyNamingPolicy = JsonNamingPolicy.SnakeCaseLower };

    /// <summary>May block, so call it off the UI thread.</summary>
    public static JsonNode? Run(JsonObject command)
    {
        var reply = Call(command.ToJsonString());
        try
        {
            var json = JsonNode.Parse(Marshal.PtrToStringUTF8(reply)!)!;
            if (json["error"] is { } error) throw new InvalidOperationException(error.GetValue<string>());
            return json["ok"];
        }
        finally { Free(reply); }
    }

    public static List<Received> GetHistory() =>
        Run(new() { ["do"] = "history" }).Deserialize<List<Received>>(Names) ?? [];

    public static List<NetworkCard> GetNetworks() =>
        Run(new() { ["do"] = "networks" }).Deserialize<List<NetworkCard>>(Names) ?? [];

    public static List<HelpPage> GetHelp() => Run(new() { ["do"] = "help" }).Deserialize<List<HelpPage>>(Names) ?? [];

    public static Status? GetStatus() => Run(new() { ["do"] = "status" }).Deserialize<Status>(Names);
}

public sealed class Status
{
    public string Device { get; set; } = "";
    public string Kind { get; set; } = "";
    /// <summary>Ours on this network, or empty.</summary>
    public string Address { get; set; } = "";
    public int? Port { get; set; }
    /// <summary>What the user chose, or null.</summary>
    public int? OwnPort { get; set; }
    public string? Network { get; set; }
    public int SearchMs { get; set; } = 800;
    public bool AcceptAll { get; set; }
    /// <summary>What new devices must know before they may send.</summary>
    public string? Pin { get; set; }
    /// <summary>Whether receiving is off.</summary>
    public bool Hidden { get; set; }
    public PinQuestion? PinQuestion { get; set; }
    public bool LocalOnly { get; set; }
    public string Code { get; set; } = "";
    public Progress Progress { get; set; } = new();
    public Invite? Invite { get; set; }
    public List<Device> Nearby { get; set; } = [];
    public List<Device> Paired { get; set; } = [];
    public List<Device> Favorites { get; set; } = [];
    public bool Scanning { get; set; }
    public bool AutoAccept { get; set; }
    public bool KeepHistory { get; set; }
    /// <summary>Changes whenever the history does.</summary>
    public ulong History { get; set; }
    public string Folder { get; set; } = "";
    /// <summary>Whether the user chose the folder.</summary>
    public bool OwnFolder { get; set; }
    /// <summary>Present while a web link is shared.</summary>
    public Link? Link { get; set; }
}

public sealed class Link
{
    public string? Pin { get; set; }
    /// <summary>People waiting to be let in.</summary>
    public List<Visitor> Visitors { get; set; } = [];
    public bool Secure { get; set; }
    /// <summary>What came in, or null if the link offers something instead.</summary>
    public List<Arrived>? Arrived { get; set; }
    public Incoming? Incoming { get; set; }
}

public sealed class Arrived
{
    public string Title { get; set; } = "";
    public string Peer { get; set; } = "";
    public string? Text { get; set; }
}

/// <summary>What a browser is sending right now.</summary>
public sealed class Incoming
{
    public string Title { get; set; } = "";
    public long Bytes { get; set; }
    public long Size { get; set; }
}

/// <summary>A device that we send to wants its PIN.</summary>
public sealed class PinQuestion
{
    public ulong Id { get; set; }
    public string Peer { get; set; } = "";
    public bool Wrong { get; set; }
}

/// <summary>A network that this PC is connected to.</summary>
public sealed class NetworkCard
{
    public string Id { get; set; } = "";
    public string Name { get; set; } = "";
    public string Ip { get; set; } = "";
}

public sealed class HelpPage
{
    public string Title { get; set; } = "";
    public List<HelpSection> Sections { get; set; } = [];
}

public sealed class HelpSection
{
    public string Title { get; set; } = "";
    public string Text { get; set; } = "";
}

public sealed class Visitor
{
    public ulong Id { get; set; }
    public string Name { get; set; } = "";
}

public sealed class Recipient
{
    public string Name { get; set; } = "";
    public string State { get; set; } = "";
}

/// <summary>One thing chosen to send: a file, a folder, or the text.</summary>
public sealed record Item(string Name, string? Path)
{
    public string Glyph => Path is null ? "\uE8E4" : Directory.Exists(Path) ? "\uE8B7" : "\uE8A5";
}

public sealed class Device
{
    public string Id { get; set; } = "";
    public string Name { get; set; } = "";
    /// <summary>Such as "phone", or empty if unknown.</summary>
    public string Kind { get; set; } = "";
    public string Model { get; set; } = "";

    /// <summary>Which drawing stands for it.</summary>
    public string Shape => Kind != "" ? Kind
        : new[] { "mac", "desktop", "laptop", "windows", "pc" }.Any(word => Name.Contains(word, StringComparison.OrdinalIgnoreCase))
            ? "laptop" : "phone";
}

public sealed class Invite
{
    public ulong Id { get; set; }
    public string Peer { get; set; } = "";
    public bool Paired { get; set; }
    public Summary Summary { get; set; } = new();
    /// <summary>Empty if there are too many to choose from.</summary>
    public List<Offered> Files { get; set; } = [];
}

public sealed class Offered
{
    public string Path { get; set; } = "";
    public long Size { get; set; }
    public string Name => Path[(Path.LastIndexOf('/') + 1)..];
}

/// <summary>Something that was received.</summary>
public sealed class Received
{
    public ulong Id { get; set; }
    public long Time { get; set; }
    public string Peer { get; set; } = "";
    public string Title { get; set; } = "";
    public long Size { get; set; }
    public List<string> Saved { get; set; } = [];
    public string? Text { get; set; }

    public string Glyph => Text is not null ? "\uE8E4" : "\uE8A5";
    public string Heading => Text ?? Title;
}

public sealed class Summary
{
    public string Title { get; set; } = "";
    public int Files { get; set; }
    public long Size { get; set; }
    public bool IsText { get; set; }
}

public sealed class Progress
{
    public string State { get; set; } = "idle";
    public bool Sending { get; set; }
    public string Peer { get; set; } = "";
    public string Title { get; set; } = "";
    public long Size { get; set; }
    public long Bytes { get; set; }
    public long ResumedFrom { get; set; }
    public string Route { get; set; } = "";
    public string Message { get; set; } = "";
    public List<string> Saved { get; set; } = [];
    public string? Text { get; set; }
    public List<Recipient> Recipients { get; set; } = [];

    public bool Finished => State is "done" or "failed";
    public bool Busy => !Finished && State != "idle";
}
