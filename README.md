# Mediathingy

Selective sync for media libraries, with Syncthing.

**Browse your whole media library offline, mark items for download, and [Syncthing](https://syncthing.net) does the rest.**

![The library on a computer: titles on this device first, then everything else](docs/images/desktop.jpeg)

<p>
  <img src="docs/images/library.jpeg" width="32%" alt="Library on an Android phone, with badges on what is downloaded">
  <img src="docs/images/title.jpeg" width="32%" alt="A TV show being downloaded, with the space it takes">
  <img src="docs/images/queue.jpeg" width="32%" alt="Queue of downloads and deletions">
</p>

## How it works

Your media sits on a server or a computer at home, shared with Syncthing. Your phone or laptop can't hold all of it.

- **Browse offline.** Metadata, posters and descriptions are synced to your device, videos are not.
- **Tick a movie, a season or an episode.** The Syncthing ignore list is edited to let it through.
- **Untick it.** The local copy is deleted after a configurable delay.

Mediathingy transfers and plays nothing itself. It edits the ignore list of one Syncthing folder, and opens videos in your usual player. No account, no cloud, nothing to install on the server: it only talks to Syncthing on the same device.

## Install

Get the latest version from the [releases page](https://github.com/trecoool/mediathingy/releases/latest).

Currently supported: Android (64-bit ARM) and Debian-based Linux (Ubuntu 24.04, Linux Mint 22 or later).

You also need [Syncthing](https://syncthing.net) on the same device.

## Set up

**On the device that holds the media library**

1. In Syncthing, share the folder that contains your libraries, each in its own subfolder:
   ```
   Media/
   ├── Movies/
   └── Shows/
   ```
2. Set this folder to **Send Only**, so that no other device can change the originals.
3. Optionally, ignore anything that shouldn't show up in Mediathingy.
4. Share it with the devices on which you'll install Mediathingy. Don't accept it there: Mediathingy will set it up, so that nothing is downloaded before you choose.

**On your phone or laptop**

1. In Syncthing, copy the API key from the settings.
2. Open Mediathingy, and paste the key. The address is already filled in.
3. Select the shared folder, and where to save it on this device. An empty folder is best, as Mediathingy owns it entirely. See [What gets deleted](#what-gets-deleted).
4. Choose the artwork to download for every title, then start.

Ideally, do the first start on the same network as the server: the list of all files has to arrive first, and it can be large.

**Metadata.** Descriptions come from `.nfo` files and images such as `poster.jpg` and `banner.jpg` next to the videos, as Jellyfin, Emby, Kodi or tinyMediaManager can save them. Without them, titles come from file names.

**Rough figures.** For a library of 15,000 items (around 2,000 titles), count around 3 GB for the index and metadata, with posters and banners enabled.

## What gets deleted

The media folder on your device is a **mirror** of what you ticked. Only files inside it are ever deleted:

- what you untick, with its subtitles,
- the artwork and libraries you no longer want,
- **any other file that your media device doesn't have**, such as something you put there yourself.

They first wait in the queue, where you can keep them or delete them at once. Files that exist nowhere else are marked "Only copy". Deletions only happen while the app is open.

## Development

Rust and plain JavaScript, built with [Tauri 2](https://v2.tauri.app) on GitHub Actions. To try the interface with sample data, without building anything:

```sh
python3 -m http.server -d ui
```

Before contributing, read [CONTRIBUTING.md](CONTRIBUTING.md).

## License

[GPL 3.0](LICENSE).

Not affiliated with the Syncthing project. The pictures show films in the public domain, and [Blender open movies](https://studio.blender.org/films/) (CC BY, Blender Foundation).
