# Contributing

Read this before changing code: the rules, and the traps found the hard way. Before touching what talks to Syncthing, read [docs/syncthing.md](docs/syncthing.md) too.

## Principles

- **No server component.** Nothing of ours runs on the device that provides the media.
- **The app is optional at runtime.** Syncthing does the transfers; Mediathingy merely modifies its ignore list.
- **Offline first.** Browsing and ticking work with no network. The only thing contacted is the Syncthing on the same device.

## Safety invariants

1. A media folder never runs without its filter: add it paused, write the ignore list, read it back, then unpause. Otherwise it would download the whole library.
2. Nothing is deleted at once: a file waits in a visible queue (24 h by default), where it can be kept. Only the user can skip the delay, with a confirmation. Delete only inside the media folder, and only what the list keeps out or what no other device has. Before the app queues a file nobody asked for, and again before deleting it, the index must prove that no other device has it: no proof, no deletion. Folders left empty are removed too, while Syncthing is idle: never a hidden one, nor one the list lets in.
3. Edit only our marked block in the ignore list, always on top. Keep the other lines, and tell that they no longer have an effect; only the user can have them removed.
4. If the media folder is inside another Syncthing folder, that one must ignore it, by a plain line naming it or a folder above it, before any `!` rule and before ours starts.
5. Folders the app creates are receive-only. Send/receive is accepted with a notice.
6. Never log or commit the API key. Its file is readable by the user only.

## Choices and deletions

- The saved choices (ticks, artwork, hidden libraries, deletion queue) are the reference; our block in the ignore list is only their rendering. Applying means "make the list equal to the choices", so it can be repeated or interrupted anywhere.
- `core/src/apply.rs` is the only code that writes the list. It pauses the folder before taking anything away, and saves first that the app did it: a crash is repaired, a pause by the user is respected.
- `core/src/sweep.rs` is the only code that deletes files, and only while the list in force is exactly ours.
- The media folder is a mirror: a file nobody asked for is ticked if the index has the same one, queued otherwise. No clear answer: nothing is decided. Files the user chose to keep are never queued nor ticked by the app.
- In a folder that also sends, deleting a file the list lets in would delete it on the other devices: it is left alone.
- An index still arriving makes every file look unwanted, and Syncthing does not tell when it is complete. `core/src/provider.rs` therefore waits for a quiet time of the device providing the media. Its `sequence` alone proves nothing: a rebuilt index is numbered anew.
- The local database is a cache: no migrations. Raise `VERSION` in `core/src/db.rs` when a stored struct or the `.nfo` parser changes.

Known limits:

- A provider still hashing its own files looks complete. The delay, and a second check before deleting, are there for that.
- Syncthing can replace a video of the same size with another content.
- A library whose own folder is not in the index yet is not listed, and nothing tells it.
- A show without `tvshow.nfo` whose subfolders carry years is split into several titles.

## Platform traps

- **Android, `gen/android`** is committed: `tauri android init` overwrites only `BuildTask.kt`.
- **Android, opening a video:** `open_file` of `tauri-plugin-android-fs` always shows the app chooser, never the default player.
- **Android, removing a folder** deletes all it holds: the check for an empty one in the plugin passes when the system does not answer. List it just before.
- **Linux, disk not connected:** an entirely empty media folder is an error, never "no file here". It holds at least Syncthing's marker.
- **Linux, links** inside the media folder are never followed, not even to delete.
- **Linux, NVIDIA:** WebKitGTK's DMABUF renderer draws white lines while scrolling, so the app sets `WEBKIT_DISABLE_DMABUF_RENDERER=1`.
- **Linux, power saver:** WebKitGTK halves its frame rate: not a bug of the page.
- **Linux, memory:** glibc kept 3 GB after decoding posters, so the app fixes its `mallopt` threshold at startup.

## Build, test, release

- **Build here:** `tools/build.sh [test] [deb] [apk]`, all by default; its head tells what it needs. It works in `~/.cache/mediathingy/build` and leaves the packages in `out/` there. The APK needs the signing key in `private/`.
- GitHub Actions does the same on `main` and for a release. Everything builds with `--locked`: after a dependency change, commit the lock file too.
- **Try it on a phone:** `tools/build.sh apk`, then `adb install -r`. Without the key: `gh workflow run android.yml --ref <branch>`, `tools/fetch-apk.sh <run id> <dir>`.
- **Interface:** `python3 -m http.server -d ui`, with sample data. A call added to `ui/backend.js` is added to `ui/sample.js`.
- **Page tests:** `python3 ui-tests/run.py`, in headless Firefox (needs Python `websockets`). Not in CI.
- **Release:** raise `version` in `src-tauri/tauri.conf.json`, push, then push the tag `v<version>`. Write the notes of the draft, publish it. Every APK must have the same signing key (repository secrets), or phones refuse the update.
