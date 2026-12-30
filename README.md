# Finch

**Finding one PDF shouldn't be a whole side quest.**

The plan for Finch is simple. Open folders faster than File Explorer, find files by name faster than Windows Search, and use less RAM doing it. That's the goal for the full release. We'll bring the benchmark receipts.

For now, v0.15 is a Rust prototype you can run from a single .exe. Open Downloads, hit **Ctrl+F**, type `final`, and sort by **Date modified** to see which of your 12 “final” drafts is actually final.

**[Download Finch v0.15 for Windows x64](https://github.com/mightyxdrip-lgtm/Finch/releases/download/v0.15/Finch-v0.15.exe)** · [Release notes](https://github.com/mightyxdrip-lgtm/Finch/releases/tag/v0.15)

![Finch v0.15 showing sample project files sorted by name](Finch-v0.15.png)

## Try the demo

Run the standalone executable on a 64-bit Windows PC with DirectX 12. It opens your user folder. You can also pass a folder path as the first argument.

| Action | Control |
| --- | --- |
| Open a folder or launch a file in its default app | Double-click a row |
| Jump to a path | Ctrl+L, type the path, then Enter |
| Filter this folder by name | Ctrl+F |
| Clear the filter | Esc |
| Reverse the sort order | Click the active column heading |
| Reload the folder | F5 |

Folders stay first in either direction. The sort order carries over when you navigate or refresh.

This prototype searches the current folder only. It skips hidden and system entries and has no commands to edit, move, or delete files.

## Build from source

Use stable Rust for Windows x64 (MSVC), the Visual Studio C++ Build Tools, and the Windows SDK. Run these commands in the repository root.

```powershell
cargo test --release --locked
cargo build --release --locked
```

The executable is written to `target\release\finch.exe`. The optional large-folder test uses a separate benchmark fixture and is skipped by default.

## AI usage

I wrote Finch's code myself. I used OpenAI Codex to recheck my code for bugs, help with some debugging, and format my code. I also used Codex to write the README and project descriptions.
