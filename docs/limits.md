# Known limits of 0.1

- The translations were made by an AI and no native speaker has checked them.
- "Stop" ends a transfer on the screen, but one that is already sending can run on
  until it is done. A fix is planned.
- The automatic tests for iPhone and iPad run in the simulator.
- The Linux and Windows command lines are built and tested on GitHub
  (`.github/workflows/build.yml`), but have not been tried by hand.
- The Mac app is not notarized, so other Macs will warn before opening it.
- iPhones need Apple's multicast permission to find nearby devices. Without it,
  use codes. iOS also pauses transfers soon after the app leaves the screen.
- One transfer at a time. The phone app must be open to be offered something.
- A nearby device can call itself anything. Pair by code when that matters.
- Web links are plain HTTP unless "Encrypt" is on. Someone watching the network
  could then see the PIN and the files. With encryption, browsers show a warning,
  because nobody vouches for a certificate that the device made itself.
- Uploads from a browser are checked for size but, unlike transfers between
  apps, not by hash, and they start over if they are cut off.
- The Windows app speaks English only, has one color, and is not in the share menu.
- Android's newest Material 3 needs SDK 37. This uses the version for SDK 36.
- Folders sent from a phone are limited to 800 files. Empty folders are skipped.
- iroh's free public relays are throttled and meant for testing. A real product
  needs its own relay or a paid one.
- By default, iroh's public servers see device IDs and IP addresses, though not
  file names or contents.
