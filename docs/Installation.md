# Install ChoreoApp and try a rehearsal

Visit the [ChoreoApp website](https://movgp0.github.io/RChoreoApp/). The download options described here appear after the first manual deployment of the new homepage. If you land directly in the editor, you are using the earlier web-only site.

| Device | Choose |
| --- | --- |
| Browser on a computer or tablet | **Launch web app**. No installation required. |
| Windows PC with an Intel or AMD 64-bit processor | **Windows x64** |
| Windows PC with an ARM processor such as Snapdragon | **Windows ARM64** |
| Android 9 or later with 64-bit ARM or x86 support | **Android APK** for installation outside Google Play |
| Mac or Linux | Use the web app. Developers can also get the matching binary ZIP from a [version release](https://github.com/MovGP0/RChoreoApp/releases) when available. |

## Windows

1. Check **Settings → System → About → System type**. Use the processor type to distinguish x64 from ARM64.
2. Download the matching EXE and save it in a folder where you can find it again. The file is the application itself.
3. Check the download before running it. These builds do not have a publisher signature. If Windows or your organization blocks the file, use the browser version or consult your administrator.
4. Open the EXE. To update, save your work, close ChoreoApp, and replace the old EXE with the newer verified download.

## Android

1. Download **ChoreoApp-android.apk** from the project site. Keep your rehearsal files in a folder you can back up.
2. Open the APK from Downloads. If prompted, review the source and allow installation from that browser or file manager only if you trust the download and your device policy permits it.
3. Review the installation prompt and choose **Install**. Afterwards, revoke the temporary permission for that source under **Install unknown apps**. Exact labels depend on the device.
4. If Android rejects an update, check the signing certificate and version with the maintainer. A build signed with another key may require a fresh installation. Back up your work before uninstalling because Android may remove app data.

## Verify the download

Download **SHA256SUMS** from the same publication as the app. In PowerShell, run the following in the folder containing your download, changing the filename to match your device.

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
