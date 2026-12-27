# Contributing to Hopdrop

Bug reports, translations, documentation and code are all welcome.

## Report a bug or suggest something

Open an issue. For a bug, say which devices and versions you used, what you did,
and what happened. Security problems go by email instead: see [SECURITY.md](SECURITY.md).

## Change something

1. For anything large, open an issue first, so that nobody works in vain.
2. Fork the repository and make a branch.
3. Make the change. See [how to build each app](docs/building.md) and
   [where things are](docs/architecture.md).
4. Run what applies:

   | You changed | Run |
   |---|---|
   | `core/`, `cli/`, `bridge/` | `cargo test` |
   | `apple/` | `./build-apple.sh` and `./test-phone.sh` |
   | `android/` | `./gradlew lint assembleDebug` in `android/` |
   | `windows/` | GitHub builds it for every pull request |
   | Any text in the apps | `python3 lang/update.py` |
   | `site/` | `npm run build` in `site/` |

5. Open a pull request against `main`. Say what changes for the user and how you
   checked it. Add a picture if it can be seen.

`main` is protected: changes arrive through pull requests only.

## Good to know

- Behavior that all apps share belongs in `core/` or `bridge/`, not in one app.
- Each app follows its own platform. Flat colors only, no gradients.
- The translations were made by an AI. Corrections from native speakers are
  especially welcome: each language is one file in `lang/`.
- Hopdrop has no account, no ads and no statistics. Changes that add any of these
  will not be accepted.

By contributing you agree that your work is released under the [MIT license](LICENSE).
Everyone here follows the [code of conduct](CODE_OF_CONDUCT.md).
