# Using Hopdrop

## Command line

Every command starts with `hopdrop`, such as `hopdrop send photo.jpg`. Install it with
`cargo install --path cli`.

| Command | What it does |
|---|---|
| `send <files or folders>` | Shows a code to scan. Scanning it pairs the device |
| `send <files> --to "Pixel 9"` | Asks a device to accept. Takes a name, ID or IP address. Repeat `--to` for several |
| `text "hello" --to "Pixel 9"` | Sends text |
| `receive --to ~/Downloads` | Waits for others to send, and asks before accepting. Answer with numbers to take only those files |
| `receive <code>` / `receive --last` | Fetches with a code, or from the last paired device |
| `link <files>` | Shares through a web page, for devices without the app. `--pin` requires a PIN, `--https` encrypts |
| `inbox --to ~/Downloads` | Lets browsers send files and text here. Takes `--pin` and `--https` too |
| `history` | Lists what was received. `--clear` empties the list |
| `nearby`, `devices`, `forget <id>` | Lists nearby or paired devices, or unpairs one |

`receive --yes` accepts from paired devices without asking. `receive --pin 2468`
asks devices you don't know for that PIN. `--local-only`
contacts no outside server. `--relay-only` forces the path used when no direct
one exists.

## Sending from the apps

Choose what to send, then who gets it. Or tap a device first.

- What: files, folders, photos, text, the clipboard, and on Android installed
  apps. "Add more" combines them. Text that goes with files becomes a file.
- From elsewhere: the share sheet on phones. On the Mac, the share menu of other
  apps (turn on "Show in the share menu" in Settings first), dropping files on the
  window or Dock icon, or "Open With" in Finder. On Windows, dropping on the window.
- Who: one device, several at once ("Select"), a code, or a web link with an
  optional PIN (yours or a random one), encryption, and approval of each visitor.
- Favorites keep a device at hand under your own name for it. They grant nothing
  unless "Accept from known devices" is on.
- If a device does not show up, search again, or enter its address.

## Receiving in the apps

- Accept everything, or choose files and give them other names first. Offers of
  more than 1000 files can only be accepted whole.
- On the Mac, ⌘↩ accepts and Esc declines. With a keyboard on Android, Ctrl+Enter
  accepts.
- On the Mac, "Open at login" keeps Hopdrop ready in the menu bar.
- "Accept from known devices" skips the question for paired devices and
  favorites. It is off at first.
- "Accept from everyone" skips it for all. "Ask new devices for a PIN" makes
  unknown devices give a PIN first. After five wrong ones, all wait a minute.
- Turning "Receiving" off hides the device and refuses everything.
- "Receive through a link" opens a page where any browser on the network can drop
  files or text. It takes the same options as sharing a link.
- Files go to Downloads, on iPhones to Hopdrop's own folder, or to a folder you
  choose in Settings.
- On phones, pictures and videos go to Photos or the gallery. Settings turns this
  off. Those inside a received folder stay in that folder.
- "Received" lists the last 100 things that arrived. Clearing it keeps the files.
  Settings can turn the list off.

## Settings and languages

Settings also holds the device's name, type, model and address; language, theme,
any main color and animations; and under Advanced (on the Mac: Network) a fixed port, the network to
use, the search time and a restart. Help pages explain problems, ways to send,
privacy and what is new. They are one file: `bridge/src/help.json`.

The apps and web pages speak English and 32 other languages, and follow the system
or browser until you choose one. The command line and the Windows app are English
only.

Update every device: the apps cannot exchange files with builds from before 0.6 of the
old numbering, which ended at 0.7 when the apps started again at 0.1.

To contact no outside server from the apps, turn on "Local network only".
