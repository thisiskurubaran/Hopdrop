# How Hopdrop is built

- Each device has a key pair, and iroh encrypts every connection end to end.
  Relays carry encrypted data and cannot read it.
- Files always flow one way: the receiver dials the sender and fetches. To start
  from the sending side, the sender first sends an invitation.
- Unfinished downloads live in a hidden folder named after their content. Files
  move into place only after every one matches its BLAKE3 hash.
- Listening devices also answer on TCP port 53418 (up to 53421) with their ID, so
  that they can be found by address where multicast is blocked. The ID is only a
  hint: the device must still prove it.
- A code holds the sender's address and a random secret that admits one device.
  Accepting an invitation from an unpaired device does not pair with it.

## Where things are

- `core/`: identity, pairing, discovery, transfer, resume and web links.
- `cli/`: the command line.
- `bridge/`: what every app calls: JSON commands in, JSON status out.
- `apple/`: the Mac, iPhone and iPad app. `Shared/ContentView.swift` holds the
  areas (Send, Receive and Settings), which are tabs on iPhone and a sidebar on the Mac,
  `Shared/Palette.swift` the colors, `Share/` the entry in
  the share menu.
- `android/`: the Android app.
- `windows/`: the Windows app. `MainWindow.xaml` holds the pages, `Sending.cs`,
  `Receiving.cs`, `Transfer.cs` and `Settings.cs` what they do, `App.xaml` the colors,
  `Art.cs` the drawings.
- `site/`: the website.
- `store/`: texts and pictures for the app stores.
- `lang/`: the translations, one file per language. Run `python3 lang/update.py`
  after changing any text: it lists what a language lacks.
