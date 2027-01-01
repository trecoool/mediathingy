# How Syncthing behaves

Checked in the v2.1.0 source or on a running v2.2.0.

**Ignore list and folders**

- The list is reread at every scan and before every pull. A pull already running keeps the old one: only a pause and a resume apply it at once. Partial downloads are kept, for a day.
- The call that pauses a folder returns once its downloads have stopped.
- `POST /rest/db/ignores` creates the directory and scans the whole folder; no smaller scan overtakes it. A tick takes the time of a scan to start.
- `GET /rest/db/ignores` works while paused. `expanded` has `#include` resolved.
- `PATCH` on a folder resets the fields that have a default: send the whole folder back. Any change restarts the folder, and its scan.
- With `copiers: 1`, downloads of two files hardly overlap (read in the source, not tried).
- Ignored files and folders deleted locally are not propagated, nor counted as local changes. A download creates the folders it lacks, ignored ones too.
- HTTPS comes with a self-signed certificate: accept it for the configured local address only.

**Index**

- `browse` and `file` fail on a paused folder: what a new folder would download can't be listed before it runs.
- `browse` lists the global tree, ignored files included, those flagged `invalid` left out. It fails with `could not find child '…'` when a file is known before its folder: while an index arrives, or for good when the sender ignores the folders themselves. Without `levels`, one such file fails the whole answer.
- `/rest/db/file` answers 404 only when no device has the file. Otherwise `global` can have an empty name, or be the local version. `availability` lists connected devices only: empty proves nothing.
- In a receive-only folder, a file added or changed here is `invalid`, with `localFlags` 8, and no device wants it. It is `global` only when no device has a valid version: that is the proof used before deleting. `/rest/db/localchanged` lists these files, deleted ones included.
- `/rest/db/completion`: `remoteState` is `valid` only while the device is connected and shares the folder, unpaused. `sequence` is that of the last entry received; how many are missing is not exposed.
- An index has no end mark. A new index ID, announced at a connection, starts it again from 0.
- Files ignored by the sender are announced without hashes, which are most of an index (about 60 KB per video to receive, twice that on disk). Ignoring there what should not be offered makes it much smaller.

**Events and connections**

- `/rest/events` without `events` gives the last 1,000 since Syncthing started. With `events`, another buffer is used, empty until the first call: so is `DownloadProgress`, which gives the bytes done per file.
- `/rest/system/connections`: `startedAt` is that of the oldest connection to a device. `primary` and `secondary` have their own.
