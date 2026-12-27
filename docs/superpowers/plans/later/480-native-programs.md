# Windows, Mac and Linux programs without Rust
<!-- dangle: depends=470 -->

Read first: `AGENTS.md`, `docs/design/publish.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

`strobe publish <folder> --to windows|mac|linux` makes a program from a ready-built player by adding the game to it. It works on any of the three systems for all three, needs no compiler and no internet, and takes seconds.

Files: new `crates/strobe-publish/src/native.rs`, `src/mac.rs`, `src/windows.rs`; `crates/strobe-publish/Cargo.toml`, `src/lib.rs`; `crates/strobe-desktop/src/lib.rs` (`inside`); `crates/strobe-pack/src/lib.rs` (the tail); `crates/strobe-cli/src/main.rs`; new `scripts/players.sh`, `.github/workflows/players.yml`; `README.md`.

## Players

Named `strobe-player-windows-x64.exe`, `strobe-player-macos-arm64`, `strobe-player-macos-x64`, `strobe-player-linux-x64`, `strobe-player-linux-arm64`. Found by `player(name)` of 440: `STROBE_PLAYERS`, then `players/` beside the program, then `target/players` in our own source folder. They always lay out text; there is no second kind, since 600 KB does not matter in a program. Missing: "The Windows player is missing. Install Strobe again, or build it with scripts/players.sh."

`scripts/players.sh` builds the one for this computer with `--profile player` and copies it to `target/players`. `.github/workflows/players.yml`, started by hand (`workflow_dispatch`) and for version tags, builds all five on GitHub's own Windows, Mac and Linux machines and keeps them as artifacts. Linux on the oldest Ubuntu that GitHub offers, so that older systems can run it too. Do not start it; you cannot test it, so say so. Only actions from `actions/` with a fixed version.

## The tail: Windows and Linux

Behind the program's last byte: the `game.strobe`, then 16 bytes: its length as `u64` little-endian, then `STROBEND`. In `strobe-pack`: `pub fn attach(program: &mut Vec<u8>, game: &[u8])` and `pub fn attached(file: &mut (impl Read + Seek)) -> io::Result<Option<Vec<u8>>>`, which reads the last 16 bytes first and checks that the length fits. `inside()` in `strobe-desktop` uses it on `std::env::current_exe()`; on Linux open `/proc/self/exe`, which works after the file was moved.

Attaching to a program that has a tail already replaces it. On Linux and Mac set the permissions to 755. Test on Linux that the program still starts after `strip` is **not** run on it; say in the README that `strip` would remove the game.

**Windows, before attaching:** icon, name and version in the program's resources with `editpe = "0.2"` (BSD-2-Clause, plain Rust, works on every system). A signature the player may have is removed first, since the change breaks it. The maker's icon is a PNG, at least 256 square: make sizes 16, 32, 48 and 256 by averaging (the code from plan 040 for smaller levels) and put them in as PNG entries. No icon: Strobe's own. If the maker signs the result later, the signature comes behind our tail: so `attached` must also find the tail when it is not at the very end. Read the PE header's certificate table (directory entry 4 gives its offset): the tail then ends there, up to 8 bytes of padding before it.

## Mac

A folder, packed as a zip:

```
First bounce.app/Contents/Info.plist
                          MacOS/First bounce          the player
                          Resources/game.strobe
                          Resources/icon.icns
```

- `Info.plist`, written as text with escaping: `CFBundleName`, `CFBundleDisplayName`, `CFBundleIdentifier` (`games.strobe.<id>`, or `game.bundle` in `strobe.yaml`; it and `game.version` are entries in `SETTINGS`, 062), `CFBundleExecutable`, `CFBundleIconFile`, `CFBundlePackageType` APPL, `CFBundleShortVersionString` and `CFBundleVersion` (`game.version`, else 1.0), `LSMinimumSystemVersion` 11.0, `NSHighResolutionCapable` true.
- One program for both kinds of Mac: join the two players into a universal file. The form is simple (magic `0xcafebabe`, count, then for each: cpu type, subtype, offset, size, alignment 2^14, all big-endian); write it in `mac.rs` with a test, no crate.
- `icon.icns`: magic `icns`, length, then PNG entries `ic07` 128, `ic08` 256, `ic09` 512, `ic10` 1024. Also written by hand.
- **Signing without a name.** Apple silicon refuses a program with no signature, and changing the bundle breaks the player's own. `apple-codesign = "0.29"` (MPL-2.0, used here unchanged, only in the editor; `default-features = false`) signs a bundle on any system: `UnifiedSigner` with `SigningSettings::default()` and no key gives an ad hoc signature with a seal over the resources. If the crate adds more than 15 MB to `strobe` or does not build on all systems, stop and report; do not write a signer.
- The zip keeps the permissions (755 for the program) and no `__MACOSX`. With `zip`: `SimpleFileOptions::unix_permissions`.

## The instruments' notice

The instruments of 350 are under the MIT licence, whose notice must go with every copy. When the pack's `music/instruments.sf2` holds anything from the editor's own instruments, `strobe-publish` puts `music/instruments-LICENSE.txt` into the pack, the constant in `bank.rs` of 350, for every target. A person must be able to see it too: on a Mac also `Contents/Resources/instruments-LICENSE.txt`, for Linux beside the program in the `.tar.gz`, for Windows beside the `.exe` as `First bounce - instruments licence.txt`. An instrument file of the project's own brings no notice. Make it one function in `strobe-publish`, for every target: 355 uses it for web games.

## The command

Output in `published/`: `First bounce.exe`, `First bounce (Mac).zip`, `first-bounce-linux.tar.gz` with the program and, for menus, a `.desktop` file and the icon (`flate2` and `tar`, both MIT or Apache-2.0; tar keeps the permissions). `--arch arm64` for Linux. `--to all` makes the page, the one file and the three programs.

After Windows, print: "Windows may warn that the maker is unknown. More info, then Run anyway." After Mac: "A Mac refuses it at first. The player can allow it in System Settings, Privacy and Security. Only a paid Apple certificate changes that."

A game whose `needs` has something the player cannot do must fail while publishing, not at the friend's house: compare with the list that `strobe-player --can` prints when it is a player for this system, else with `strobe_pack::KNOWN`.

## Tests

- `attach` and `attached`: with, without, twice, cut off, a length that is too large, and a made-up PE with a certificate behind the tail.
- On Linux: build the debug player, publish a copy of `first-bounce`, move the program to another folder, and run it with `scripts/hidden.sh` and `--shot`: the picture is the game's. Run with `env -i` plus what `hidden.sh` sets, to see that nothing from our source folder is needed.
- Mac, on any system: unzip and check names and permissions; the plist of a game called `Tom & Jerry`; the universal file's header read back; `icns` read back. The signature: read it with `apple-codesign`'s own reader and check that it covers `game.strobe` (change a byte and the check fails). For this use a small Mach-O file as the player: if there is none, take one from `apple-codesign`'s way of making test files, or mark that test `#[ignore]` and say so.
- Windows: with a small PE made in the test, icon and name are read back.
- A game whose song has a piano: the notice is in the pack and in each of the three outputs. A song of waves only, and one with the project's own instruments: no notice.
- Nothing here was tried on a real Windows or Mac. Say so, and list what to try by hand: starts by double click, shows the icon, plays sound, the sentence people see at first.

## Left out

Installers, stores, certificates, updates, phones, a 32-bit Windows player, saving a game's progress (547).

## When you are done

- Quick check while working: `cargo test -q -p strobe-publish -p strobe-pack -p strobe-desktop`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
