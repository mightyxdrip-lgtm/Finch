# Finch

**Finding one file or folder shouldn't be a quest of its own.**

The plan for Finch is pretty simple: find files by their name faster than Windows Search, and open files and folders faster than File Explorer, while using less RAM than both. That's the goal for the full release. I'll bring the benchmark receipts soon as well.

For now, Finch v0.67 is a prototype I wrote in Rust. The whole thing runs from a single `.exe`.

**[Download Finch v0.67 for Windows x64](https://github.com/mightyxdrip-lgtm/Finch/releases/download/v0.67/Finch-v0.67.exe)** · [Release notes](https://github.com/mightyxdrip-lgtm/Finch/releases/tag/v0.67)

![Finch v0.67 showing two tabs, Quick access and the Details pane](Finch-v0.67.png)

## Trying it out

You'll need 64-bit Windows and DirectX 12. Run the `.exe` and Finch will open your user folder. If you want it to open somewhere else, you can pass the folder path as the first argument.

Say you've got 12 drafts in Downloads and somehow all 12 have `final` in the name. Open Downloads in Finch, hit **Ctrl+F**, type `final` and sort by **Date modified** to see which one you saved last.

| What you want to do | How to do it |
| --- | --- |
| Open a folder or launch a file in its default app | Double-click its row |
| Go straight to a folder | Press **Ctrl+L**, type the path and hit **Enter** |
| Filter the current folder by name | Press **Ctrl+F** |
| Clear the search text | Press **Esc** |
| Open a folder in a new tab | Middle-click the folder |
| Open, switch or close tabs | Ctrl+T, Ctrl+Tab or Ctrl+W |
| Narrow results by file type | Open **All items** and choose a filter |
| See file size, modified date and path | Select a file and click **Details** in a wide window |
| Reverse the sort order | Click the column heading you're already sorting by |
| Refresh the folder | Press **F5** |

Folders always show up first, whichever way you sort. Finch keeps the same sort order when you open another folder or refresh.

Press **Ctrl+F** to search the current folder. Check **Subfolders** to include nested files. For example, you can now find drafts in `Downloads\School` while browsing `Downloads`. The scan stops at 100,000 visible entries.

Finch skips hidden and system files and folders. You can't edit, move or delete files from Finch in this version.

## Building from source

You'll need stable Rust for Windows x64 (MSVC), the Visual Studio C++ Build Tools and the Windows SDK.

From the root of the repo, run both commands in order.

```powershell
cargo test --release --locked
cargo build --release --locked
```

You'll find the executable at `target\release\finch.exe`.

Two search tests use a separate benchmark folder and are skipped by default.

## How I used AI

I wrote Finch's code myself. I used OpenAI Codex to double-check my code for bugs, help me debug a few things and format the code.