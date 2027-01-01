# Medusa

**Copy a single window on Windows as easily as you would on a Mac.** Press <kbd>Left Alt</kbd> + <kbd>4</kbd>, click the window and paste it into your guide, slides or chat. The edges are clean, the background is transparent and there’s a soft shadow around the window.

**[Download the source ZIP](https://github.com/Spleeen/Medusa/archive/refs/heads/master.zip)** | [Build for Windows x64](GUIDE.md#build-on-windows) | [What’s new in 1.3.0](CHANGELOG.md)

<p align="center">
  <img src=".github/window-selection.png" width="54%" alt="Medusa highlights VLC in blue. The Settings window covers the volume slider.">
  <img src=".github/copied-window.png" width="44%" alt="The screenshot on the clipboard contains just VLC, including the volume slider and a soft shadow.">
</p>

**Notice the volume slider?** It’s hidden behind Settings on the desktop, but it’s right there in the screenshot. You can leave both windows where they are and skip the cropping.

## Try it

1. Press <kbd>Left Alt</kbd> + <kbd>4</kbd> on the number row. Your desktop freezes while you choose.
2. Point at any visible part of the window. When it turns blue, click once to copy it.
3. Press <kbd>Ctrl</kbd> + <kbd>V</kbd> to paste. Check the parts that were hidden before sharing.

Press <kbd>Esc</kbd> to cancel. Some protected windows and video players may return a blank image during playback.

## Set it up once

Click the eye in the Windows notification area. To switch to English, choose **English** under **Langue**, then click **Save**. Medusa starts automatically the next time you sign in.

<p align="center">
  <img src=".github/settings-light.png" width="49%" alt="Medusa settings in light mode with English selected.">
  <img src=".github/settings-dark.png" width="49%" alt="Medusa settings in dark mode with the shortcut and cancel instructions.">
</p>

*The demo uses [VLC media player](https://www.videolan.org/vlc/) and Medusa 1.3.0 on a test desktop. The pointer position is simulated. Medusa captured the VLC window.*

[Settings and troubleshooting](GUIDE.md#using-medusa) | [Report a bug](https://github.com/Spleeen/Medusa/issues/new/choose)

## License

Medusa source code, tests and build scripts are licensed under [GPL-3.0-only](LICENSE).

Original documentation and artwork by Nicolas Richard are licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Original artwork embedded in Medusa may also be used under GPL-3.0-only.

Third-party code, data, trademarks and artwork remain subject to their respective terms. See the [third-party notices](THIRD_PARTY.md).
