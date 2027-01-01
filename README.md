# Medusa

**Take Mac-style window screenshots on Windows.** Press <kbd>Left Alt</kbd> + <kbd>4</kbd>, click a window and paste it into a message, a slide or a guide. Medusa cuts neatly around the edges and adds a soft shadow on a transparent background.

**[Download the source ZIP](https://github.com/Spleeen/Medusa/archive/refs/heads/master.zip)** | [Build for Windows x64](GUIDE.md#build-on-windows) | [What’s new in 1.3.0](CHANGELOG.md)

## Leave everything open

You’re showing a friend where to change the volume in VLC. Your notes are covering the slider. Leave them there.

Press <kbd>Left Alt</kbd> + <kbd>4</kbd> on the number row. The desktop freezes. Point at any visible part of VLC and it turns blue.

![VLC highlighted on a Windows desktop with Chrome, Medusa settings and movie night notes in Sublime Text covering the volume slider.](.github/window-selection.png)

**Click once, then paste with <kbd>Ctrl</kbd> + <kbd>V</kbd>.** Here’s the whole player, right down to the volume slider. Your notes and browser tabs stay on your desktop.

<p align="center"><img src=".github/copied-window.png" width="640" alt="The captured VLC window with its volume slider fully visible at the bottom right and a soft shadow around the frame."></p>

## Drop it straight into a document

Paste into an app that supports transparency and the background of your slide or page shows through around the window. You can skip the image editor.

- **Changed your mind?** Press <kbd>Esc</kbd> or right-click to cancel.
- **Sharing a screenshot?** Check what was hidden first. Medusa can capture parts you couldn’t see.
- **Getting a blank image?** Some protected windows and hardware-accelerated video don’t support capture.

## Language and appearance

Medusa starts when you sign in. Click the eye in the Windows notification area to change the language or choose **Light**, **Dark** or **Use system setting**. To switch from French, choose **English** under **Langue**, then click **Save**.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/settings-dark.png">
  <img src=".github/settings-light.png" width="490" alt="Medusa’s language, appearance and shortcut settings.">
</picture>

*Captured on a Windows test desktop with [VLC](https://www.videolan.org/vlc/), Chrome, Sublime Text and Medusa 1.3.0. The pointer position is simulated. The second image is the unedited output from Medusa.*

[Settings and troubleshooting](GUIDE.md#using-medusa) | [Report a bug](https://github.com/Spleeen/Medusa/issues/new/choose)

## License

Medusa source code, tests and build scripts are licensed under [GPL-3.0-only](LICENSE).

Original documentation and artwork by Nicolas Richard are licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Original artwork embedded in Medusa may also be used under GPL-3.0-only.

Third-party code, data, trademarks and artwork remain subject to their respective terms. See the [third-party notices](THIRD_PARTY.md).
