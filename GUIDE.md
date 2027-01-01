# Medusa for Windows

## Build on Windows

Use a signed-in Windows x64 desktop. The window tests need an interactive session, even though they run on a hidden desktop. A headless SSH session will fail the window selection test.

Install [MSYS2](https://www.msys2.org/). In the **UCRT64** shell, install the build tools.

```sh
pacman -S --needed mingw-w64-ucrt-x86_64-rust mingw-w64-ucrt-x86_64-gcc mingw-w64-ucrt-x86_64-binutils mingw-w64-ucrt-x86_64-python
```

To compile the app without installing it, run this from the repository root in UCRT64.

```sh
cargo build --release --locked --manifest-path Sources/Cargo.toml
```

The default output is `Sources/target/release/medusa.exe`. This is the app itself. To run the tests and create the installer, open PowerShell in the extracted project folder. Adjust the first line if you installed MSYS2 elsewhere.

```powershell
$env:Path = "C:\msys64\ucrt64\bin;$env:Path"
cd Sources
.\package.ps1
```

The script uses the versions in [Cargo.lock](Sources/Cargo.lock), runs four checks plus two isolated tests for the desktop and clipboard, then writes `Build\Medusa 1.3.0.exe`. The build is unsigned.

## Install

Close Medusa's settings if you're upgrading. Run **Medusa 1.3.0.exe** under your usual Windows account. Keep the space after “Medusa” in the file name. It tells the program to run the installer.

Look for the eye icon in the notification area. Check the hidden icons if you don't see it. Medusa starts when you sign in.

## Using Medusa

- **Switch to English.** Click the eye, choose **English** under **Langue**, then click **Save**.
- **Copy a window.** Press **Left Alt + 4** using the number row. Click a visible part of the window, then paste with **Ctrl + V**. Press **Esc** or right-click to cancel.
- **Check the whole image before sharing.** It may show information that was covered on your desktop. Medusa puts the image on the clipboard. Windows clipboard history or sync may keep a copy.
- **If the wrong window lights up**, point to a visible part of the one you want. Fully hidden windows can't be selected.
- **If the image is blank**, try a regular window such as Notepad. Some protected or hardware-accelerated apps don't provide a complete image. A video can advance between the preview and the click.

## Roll back or remove

After upgrading from 1.2.1, close Settings and run this from the folder containing the installer to restore the previous build.

```powershell
Start-Process -FilePath '.\Medusa 1.3.0.exe' -ArgumentList '/restore' -Wait
```

To remove Medusa, right-click the eye and choose **Quit**. Press **Win + R**, open `shell:startup` and remove the Medusa shortcut. Delete `%LOCALAPPDATA%\Programs\Medusa`. Keep `%LOCALAPPDATA%\Medusa\settings.dat` if you want to reuse your preferences.
