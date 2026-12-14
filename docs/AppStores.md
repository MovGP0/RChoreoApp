# Publishing ChoreoApp in app stores

For direct downloads use the [GitHub Pages workflow](Publishing.md). Store releases need separate packaging and review.

| Store | Available here | Needed for submission |
| --- | --- | --- |
| Microsoft Store | x64 and ARM64 executables | MSIX packages with the reserved Store identity |
| Google Play | Dual-ABI APK for sideloading | Signed Android App Bundle (AAB) and Play App Signing |
| Mac App Store | Intel and Apple silicon executable targets | Sandboxed, signed application bundle and installer |
| iOS App Store | Shared Rust library checks for device and simulator | An iOS app target, Apple SDK integration, signing and an Xcode archive |

## Before submitting

Use the same reviewed revision for all packages. Keep stable application IDs, increase platform build numbers for each upload, and test upgrades over the previous release. Keep signing keys outside the repository. Prepare a support URL, privacy policy, descriptions, icons, age ratings and screenshots from the actual platform build. Check the dependencies, permissions, telemetry, music and artwork before making privacy declarations or uploading media.

Use [Four corners](https://raw.githubusercontent.com/wiki/MovGP0/RChoreoApp/examples/Four-corners.zip) for review. In the release build open the archive, play through **Diamond**, edit a path, save, close and reopen. Try a standalone choreography, replacing the music, loading an SVG and cancelling a file picker. Explain these steps in the reviewer notes.

## Microsoft Store

1. Enroll in Partner Center, create the product and reserve its name. Copy the package identity name, publisher and publisher display name into the manifest. Review the [Store readiness checklist](https://learn.microsoft.com/en-us/windows/apps/publish/store-readiness-checklist).
2. Add a Windows packaging project or stage each architecture separately. Include `rchoreo_desktop.exe`, runtime files, visual assets and `AppxManifest.xml`. Configure the full-trust desktop entry point, device families and the matching `x64` or `arm64` identity. Follow [Microsoft's version rules](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/package-version-numbering).
3. From a Windows SDK developer shell, package the two staged directories. The `packages` directory should contain only this version. These commands assume that the manifests and assets already exist.

```powershell
MakeAppx pack /d stage\x64 /p packages\ChoreoApp-x64.msix
MakeAppx pack /d stage\arm64 /p packages\ChoreoApp-arm64.msix
MakeAppx bundle /d packages /p ChoreoApp.msixbundle
```

4. Follow the [MakeAppx instructions](https://learn.microsoft.com/en-us/windows/msix/package/create-app-package-with-makeappx-tool) for validation. Sign local test packages with a trusted test certificate matching the manifest publisher. Test on both architectures with the Windows App Certification Kit and a clean user profile.
5. Upload the Store bundle in Partner Center. Complete the listings, availability, ratings, certifications and privacy information, then submit. Verify a Store install after certification.

## Google Play

1. Create a Play Console app. Confirm that `app.rchoreo.egui` in [the Android settings](../apps/android/Cargo.toml) is the intended permanent package ID. Decide how Play and sideload signing identities will coexist. Different certificates prevent in-place updates between channels.
2. Add a Gradle application module for an [Android App Bundle](https://developer.android.com/build/build-for-release). Match the current NativeActivity, native library name, icons, picker integration and manifest permissions. Build `rchoreo_android` for arm64-v8a and x86_64. Package native libraries under the corresponding `jniLibs` directories. The existing cargo-apk job outputs an APK.
3. Set a higher `versionCode`, a readable `versionName` and the required [target API level](https://support.google.com/googleplay/android-developer/answer/11926878?hl=en). Check [16 KB page support](https://developer.android.com/guide/practices/page-sizes) for every native library and the final delivered APKs.
4. Configure [Play App Signing](https://developer.android.com/studio/publish/app-signing) and protect the upload key separately. Once the Gradle wrapper and release signing exist, run `./gradlew :app:bundleRelease`. Upload the signed AAB to internal testing. Install the Play-delivered version and exercise file access, audio, haptics and reopening an archive.
5. Complete Data safety, content rating, app access, audience, privacy policy and store listing information. Check [testing requirements for personal accounts](https://support.google.com/googleplay/android-developer/answer/14151465). Review pre-launch reports and [create a production release](https://support.google.com/googleplay/android-developer/answer/9859348?hl=en) when eligible.

## Mac App Store

### Run on a Mac first

A local desktop build needs the macOS SDK, Apple linker and Rust. Start with Xcode Command Line Tools. You can test the desktop executable locally without paid enrollment. Install Rust with rustup if necessary, then run these commands from the repository root.

```sh
xcode-select --install
# After installation
xcrun --sdk macosx --show-sdk-path
cargo run --locked --release -p rchoreo_desktop
```

CI builds Intel and Apple silicon executables on separate macOS runners. To build both locally on a Mac, add `x86_64-apple-darwin` and `aarch64-apple-darwin` with rustup. For each triple run `cargo build --locked --release -p rchoreo_desktop --target <triple>`.

### Package for the store

1. Install the full Xcode application and enroll in the Apple Developer Program for distribution. Register the bundle ID and [create the app record](https://developer.apple.com/help/app-store-connect/create-an-app-record/add-a-new-app/) for macOS.
2. Add a macOS application target or packaging step. Assemble `ChoreoApp.app` with `Contents/MacOS/ChoreoApp`, `Info.plist`, app icons and resources. Use `lipo -create` for a universal executable from matching Intel and Apple silicon release revisions. Verify both slices with `lipo -archs`.
3. Configure [App Sandbox](https://developer.apple.com/documentation/xcode/configuring-the-macos-app-sandbox) and access to user-selected files for reading and writing. Test opening and replacing archives, accessing separately selected MP3s and SVGs, and reopening documents after relaunch. Use security-scoped bookmarks if access must persist.
4. Use Xcode's distribution signing and provisioning for the Mac App Store. Validate the archive in Organizer and distribute to App Store Connect. For a manually assembled app, sign the app and nested code for the Store, then create the signed installer package for [upload](https://developer.apple.com/help/app-store-connect/manage-builds/upload-builds/).
5. Follow the [Apple release checklist](#apple-release-checklist). Keep a separate distribution process for downloadable Developer ID builds outside the Store.

## iOS and iPadOS

### What can be checked now

The shared library includes the editor, file picker and haptic feedback. The GitHub build checks Rust for an ARM64 device and an Apple silicon simulator. This catches target-specific compilation errors. It cannot launch ChoreoApp on an iPhone or create an IPA.

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
cargo check --locked -p choreo_components --target aarch64-apple-ios --target aarch64-apple-ios-sim
```

### What the Mac needs

Install the full Xcode application, open it once to finish setup and install the iOS simulator runtime. Select that Xcode under **Settings → Locations → Command Line Tools**. Verify that `xcrun --sdk iphoneos --show-sdk-path` and `xcrun --sdk iphonesimulator --show-sdk-path` return SDK paths. See [Rust's Apple target guide](https://doc.rust-lang.org/rustc/platform-support/apple-ios.html).

Once an app target exists, local simulator testing does not require paid membership. For a personal device, sign in with an Apple Account and select **Personal Team** in Xcode. Free provisioning has limitations. For TestFlight and App Store distribution, enroll in the Apple Developer Program. See [membership options](https://developer.apple.com/support/compare-memberships/) and [running on a simulator or device](https://developer.apple.com/documentation/xcode/running-your-app-in-simulator-or-on-a-device).

### Application work before the first install

1. Add an iOS host and Xcode app target. One option is to build the Rust shell as a static library per SDK and expose a small native entry point. Keep device and simulator builds separate, even though both use ARM64. Integrate with Xcode using per-SDK build steps or an XCFramework.
2. Connect the app lifecycle, rendering surface, touch input, safe areas, orientation changes, keyboard, audio interruptions and suspend/resume handling. Supply the actual view for UIKit feedback and system theme changes. Register document types for choreography and archive files. Test the Files picker, export and write permissions.
3. Configure a bundle ID, deployment target, supported devices, icons, launch screen, version and build number. Test on iPhone and iPad simulators, then on a device with audio, haptics and touch. Check archive saves after backgrounding.
4. For distribution, register the ID, [create the iOS app record](https://developer.apple.com/help/app-store-connect/create-an-app-record/add-a-new-app/), set the development team and enable appropriate signing. Select a device destination in Xcode, choose **Product → Archive**, validate and [upload the build](https://developer.apple.com/help/app-store-connect/manage-builds/upload-builds/) through Organizer.

## Apple release checklist

- Check Apple's current [SDK and submission requirements](https://developer.apple.com/app-store/submitting/) before archiving.
- Complete [app privacy details](https://developer.apple.com/app-store/app-privacy-details/), any required privacy manifests, export compliance, ratings, availability, platform screenshots and review notes.
- Test the processed build through [TestFlight](https://developer.apple.com/help/app-store-connect/test-a-beta-version/testflight-overview/). Select the build for the correct platform and version, [submit to App Review](https://developer.apple.com/help/app-store-connect/manage-submissions-to-app-review/submit-an-app/) and monitor the release.
