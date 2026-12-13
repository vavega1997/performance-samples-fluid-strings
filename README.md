<h1 align="center">Performance Samples Fluid Strings - Expressive Solo String Plugin for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-2563eb?style=flat" alt="Version 2026"></p>

<p align="center"><i>Performance Samples Fluid Strings - solo strings, legato engine, articulation layers, VST plugin</i></p>

<p align="center"><img src="./assets/cover.png" alt="Performance Samples Fluid Strings on Windows, reference page banner" width="100%"></p>

<h2 align="center">💾 Install Wizard for Windows</h2>

<p align="center">
  <a href="https://vavega1997.github.io/performance-samples-fluid-strings/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## In 60 seconds

* Fluid Strings is a Windows plugin for streaming and layering expressive solo string articulations with a legato performance engine.
* Load an instrument, pick an articulation, and play your keyboard to trigger connected legato phrases.
* After you press Play, notes flow between articulations with tempo-synced transitions and no gap on overlaps.

## First 3 clicks

1. Click the instrument slot in the top bar and choose Violin, Viola, Cello, or Bass from the preset list.
2. Click the Articulation dial and rotate it to set the starting layer (Sustain, Marcato, or Spiccato).
3. Press the Play button in the transport, then play notes on your MIDI keyboard to hear the legato engine connect them.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| Ctrl+N | New patch instance |
| Ctrl+S | Save current preset |
| Ctrl+O | Open preset browser |
| Ctrl+Shift+L | Toggle legato engine on or off |
| Space | Start or stop transport playback |
| F5 | Re-render layer preview |
| F6 | Cycle articulation layer forward |
| F7 | Cycle articulation layer backward |
| Tab | Switch between articulation and mix panels |
| Ctrl+R | Reset engine state to defaults |

## Next steps
​
* **Layer blending** - Try stacking two articulations in the Mix panel to hear how the legato engine crossfades between them.
* **Expression mapping** - Assign a mod wheel or CC lane to the Expression dial so dynamics respond while you play.
* **Preset library** - Build your own folder of solo string presets and save each with Ctrl+S for quick recall.

## FAQ

### How does the legato engine handle overlapping notes?

Fluid Strings detects note overlaps and routes them through the transition model instead of retriggering, so connected phrases play as one gesture.

### Can I change the articulation of a note after recording it?

Yes. Select the note in the piano roll and use F6 or F7 to step the articulation layer forward or backward without re-recording.

### Does Fluid Strings stream samples from disk or load them into memory?

Samples stream from disk by default, which keeps memory use low; the stream buffer is adjustable in the Mix panel for slower drives.
​
## Notes

Performance Samples Fluid Strings is a product of Performance Samples. Windows, VST, and MIDI are referenced for compatibility only; all trademarks belong to their respective owners.

<!-- m:198f0ee806 -->
