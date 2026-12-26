<p align="center">
  <img src="docs/banner.svg" alt="Linux Disk Analyzer: see what fills a folder, as a sunburst chart and as a table" width="100%">
</p>

<p align="center">
  <img src="https://img.shields.io/badge/back%20end-Rust-B1C900?logo=rust&logoColor=white&labelColor=302E2D" alt="Back end: Rust">
  <img src="https://img.shields.io/badge/desktop-Tauri%201.2-B1C900?logo=tauri&logoColor=white&labelColor=302E2D" alt="Desktop: Tauri 1.2">
  <img src="https://img.shields.io/badge/front%20end-HTML%20%C2%B7%20CSS%20%C2%B7%20JavaScript-B1C900?labelColor=302E2D" alt="Front end: HTML, CSS and JavaScript">
  <img src="https://img.shields.io/badge/platform-Linux-B1C900?logo=linux&logoColor=white&labelColor=302E2D" alt="Platform: Linux">
</p>

<p align="center">
  A desktop app that scans a folder and draws everything inside it by size.<br>
  Zoom into the chart, sort the table, scan deeper or delete, all from one window.
</p>

---

> [!WARNING]
> **A right-click in the table deletes at once.** There is no confirmation and no trash, and a folder goes with everything inside it. Try the app on a folder you can afford to lose.

## How it works

```mermaid
flowchart LR
    A[Path] -->|scan| B[Rust back end<br>walks the folder]
    B --> C[(Tree of files<br>and folders)]
    C -->|JSON| D[Sunburst chart]
    C -->|JSON| E[Table]
    E -->|left-click a row| A
    E -->|right-click a row| F[Deleted for good]
```

## Screenshots

<table>
  <tr>
    <td align="center" width="50%"><img src="docs/scan.jpg" width="100%" alt="A sample folder as a sunburst chart on the left and as an unfolded table on the right"><br><sub>A scanned folder: chart and table</sub></td>
    <td align="center" width="50%"><img src="docs/zoom.jpg" width="100%" alt="The chart after a click on the Videos slice"><br><sub>Zoomed into one slice</sub></td>
  </tr>
  <tr>
    <td align="center" width="50%"><img src="docs/sort.jpg" width="100%" alt="The table of a folder with the largest file on top"><br><sub>Sorted by size, largest first</sub></td>
    <td align="center" width="50%"><img src="docs/start.jpg" width="100%" alt="The start page with the Start Analyzing button"><br><sub>Start page</sub></td>
  </tr>
</table>

<sub>The app itself, scanning a sample folder that was made for these pictures.</sub>

## Features

| | Feature | What it does |
|---|---|---|
| 🌞 | **Sunburst chart** | One slice per file or folder, as wide as its share of the space |
| 🔍 | **Zoom** | Click a slice to go in, click the centre to go back out |
| 🌳 | **Nested table** | Unfold folders and see size, owner, last access and last change |
| ↕️ | **Sorting** | Click a column title, for example for the largest or the oldest files |
| 📂 | **Scan deeper** | Left-click a row to start a new scan from there |
| 🗑️ | **Delete** | Right-click a row to remove the file or folder |

## Run it

On Ubuntu 22.04:

```bash
sudo apt install build-essential rustc cargo libwebkit2gtk-4.0-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev
git clone https://github.com/Mh-001-commit/Linux-Disk-Analyzer.git
cd Linux-Disk-Analyzer/src-tauri
cargo run --locked
```

Then press **Start Analyzing**, type a path and press **Analyze**. The app needs an internet connection, because its pages load the chart and table libraries from a CDN.

The dependencies are locked to versions from 2022. Use the Rust 1.75 that Ubuntu ships: Rust 1.100 no longer builds them. Tauri 1 also needs WebKitGTK 4.0, which Ubuntu 24.04 no longer has. Last built and run in December 2026.

## What the scan collects

Every file and folder becomes one `PathNode`. The front end receives them as nested JSON.

| Field | Meaning |
|---|---|
| `name` | Name of the file or folder |
| `value` | Its own size in bytes |
| `relative_path` | Path that starts with the scanned path |
| `absolute_path` | Full path, used for deleting |
| `UserID` | Numeric ID of the owner |
| `actime` | Last access, in UTC |
| `modtime` | Last change, in UTC |
| `node_type` | `File` or `Directory` |
| `children` | Everything directly inside it |

## Known limits

| Limit | What happens |
|---|---|
| Size column | It is titled KB but shows bytes. The chart shows KB correctly |
| Folders in the table | They show their own size (often 4096), not the size of their contents. The chart adds the contents up |
| Missing paths, broken links | The app closes when a path does not exist, or when the scan meets a broken or circular symbolic link |
| After deleting | The row stays in the table until the next scan |

<details>
<summary><b>Project layout</b></summary>
<br>

```
src/                    Front end
  index.html              Start page, with style.css and script.js
  main.html               Analyzer: chart and table, with main.js and data.json
src-tauri/              Back end
  src/main.rs             Scan and delete
  tauri.conf.json         Window and bundle settings
  icons/                  App icons
docs/                   Banner and screenshots for this page
archive/                First version and third-party examples, not part of the app
```

</details>

<details>
<summary><b>Editor setup</b></summary>
<br>

[VS Code](https://code.visualstudio.com/) with the [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) and [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer) extensions. VS Code suggests both when you open the folder.

</details>

---

<p align="center"><sub>Built with <a href="https://tauri.app">Tauri</a>, <a href="https://github.com/vasturiano/sunburst-chart">sunburst-chart</a>, <a href="https://d3js.org">D3</a> and <a href="https://tabulator.info">Tabulator</a></sub></p>
