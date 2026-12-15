# Install ChoreoApp and try a rehearsal

Visit the [ChoreoApp website](https://movgp0.github.io/RChoreoApp/) and choose the download that matches your device.

| Device | Choose |
| --- | --- |
| Browser on a computer or tablet | **Launch web app**. No installation required. |
| Windows PC with an Intel or AMD 64-bit processor | **Windows x64** |
| Windows PC with an ARM processor such as Snapdragon | **Windows ARM64** |
| Linux with an Intel or AMD 64-bit processor (`x86_64`) | **Linux x64** |
| Linux with a 64-bit ARM processor (`aarch64`) | **Linux ARM64** |
| Mac with an Intel processor | **macOS Intel** |
| Mac with an Apple M-series chip | **macOS Apple silicon** |
| Android 9 or later with 64-bit ARM or x86 support | **Android** for APK installation outside Google Play |

## Windows

1. Check **Settings → System → About → System type**. Use the processor type to distinguish x64 from ARM64.
2. Download the matching EXE and save it in a folder where you can find it again. The file is the application itself.
3. Check the download before running it. These builds do not have a publisher signature. If Windows or your organization blocks the file, use the browser version or consult your administrator.
4. Open the EXE. To update, save your work, close ChoreoApp, and replace the old EXE with the newer verified download.

## Linux and macOS

1. On Linux, run `uname -m` to identify the processor architecture. On a Mac, open **Apple menu → About This Mac** and check the chip or processor.
2. Download the matching ZIP. [Verify its checksum](#verify-the-download) before extracting it. Each archive contains one executable named `rchoreo_desktop`. Extract each version into its own folder.
3. Open a terminal in the extracted folder and run `./rchoreo_desktop`. On Linux, if the extraction tool dropped the executable permission, restore it with `chmod +x rchoreo_desktop`.

The macOS ZIP contains a standalone executable without an app bundle or notarization. If your Mac blocks it, use the [web editor](https://movgp0.github.io/RChoreoApp/app/).

## Android

1. Download **ChoreoApp-android.apk** from the project site. Keep your rehearsal files in a folder you can back up.
2. Open the APK from Downloads. If prompted, review the source and allow installation from that browser or file manager only if you trust the download and your device policy permits it.
3. Review the installation prompt and choose **Install**. Afterwards, revoke the temporary permission for that source under **Install unknown apps**. Exact labels depend on the device.
4. If Android rejects an update, check the signing certificate and version with the maintainer. A build signed with another key may require a fresh installation. Back up your work before uninstalling because Android may remove app data.

## Verify the download

Choose **Checksums** on the homepage to download `SHA256SUMS`. Use the list from the same page as the app. On Linux, run `sha256sum filename.zip`. On macOS, run `shasum -a 256 filename.zip`. Replace `filename.zip` with the name of the downloaded archive.

On Windows, run the following in PowerShell in your download folder, changing the filename to match your device.

```powershell
Get-FileHash -Algorithm SHA256 -LiteralPath .\ChoreoApp-windows-x64.exe
Get-Content -LiteralPath .\SHA256SUMS
```

Compare the hash against the line for that exact file, ignoring letter case. A match checks that the file arrived intact. If it differs, discard the download and fetch the file and checksum list again from the project site.

## First rehearsal

1. Download the [Four corners practice archive](https://raw.githubusercontent.com/wiki/MovGP0/RChoreoApp/examples/Four-corners.zip). Keep it zipped.
2. Choose **folder → Archive** and open the ZIP. Use **☰** to show the scene list.
3. Select **Four corners** and press **Play**. After eight beats the couples should reach **Diamond** at 0:04.
4. Pause, adjust a path and use **Save as → Archive** to make a portable copy. Open the copy before continuing to edit it. Check your Downloads folder if your browser saves a new file.

The [illustrated user guide](https://github.com/MovGP0/RChoreoApp/wiki) covers the toolbar, scene timing, dancer positions and movement splines.
