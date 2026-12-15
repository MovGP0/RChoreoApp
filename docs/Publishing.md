# Build and publish ChoreoApp

The [project website](https://movgp0.github.io/RChoreoApp/) changes only when a maintainer runs the Pages workflow. The web editor and all seven downloads come from one build. The homepage can be updated independently.

## Choose a workflow

| Goal | Workflow | Trigger and result |
| --- | --- | --- |
| Validate a change or download test builds | [Build all targets](../.github/workflows/build.yml) | Pull requests, pushes to `main`, pushes of `v*` tags and manual runs. Builds all targets and assembles the site. |
| Publish a versioned GitHub Release | [Build all targets](../.github/workflows/build.yml) | A pushed `v*` tag creates a release. Tags with a hyphen create prereleases. A rerun replaces stable assets and preserves existing prereleases. Pages stays unchanged. |
| Update the public website | [Publish website and downloads to GitHub Pages](../.github/workflows/build-wasm.yml) | Manual dispatch only. Reuse an approved build or rebuild the selected revision. |

Both entry points call [targets.yml](../.github/workflows/targets.yml). Check the matrix there for exact Rust target triples, [hosted runners](https://docs.github.com/en/actions/reference/runners/github-hosted-runners) and pinned packaging tools.

| Target | Output |
| --- | --- |
| Windows, Linux and macOS, each x64 and ARM64 | Six `rchoreo_desktop-<platform>-<arch>.zip` archives containing native release binaries |
| Android | `rchoreo_android.apk` with arm64-v8a and x86_64 libraries, built by cargo-apk |
| Web | `rchoreo_wasm-web.zip` with HTML, icon and the complete wasm-pack release output |
| Direct downloads | `downloads` artifact with two Windows EXEs, two Linux ZIPs, two macOS ZIPs, the Android APK and `SHA256SUMS` |

The build workflow also checks the shared iOS library for ARM64 devices and the Apple silicon simulator. This does not produce an IPA. See [Apple build prerequisites](AppStores.md#ios-and-ipados) for the remaining work.

Both Ubuntu jobs install `libasound2-dev` and check `pkg-config --modversion alsa` before compiling the audio backend. If the macOS job ends before checkout, check the selected [runner labels](https://docs.github.com/en/actions/reference/runners/github-hosted-runners). Once the runner starts, the job checks the active Xcode SDK with `xcrun`.

Open a successful run under [Actions](https://github.com/MovGP0/RChoreoApp/actions) to download artifacts. GitHub may wrap each artifact in an extra ZIP. Tagged releases include all six desktop ZIPs, the web ZIP, both Windows EXEs, the APK and the checksum list. The Windows builds are unsigned. The macOS archives contain executables without an app bundle or notarization. See [store publishing](AppStores.md) for distribution packages.

## Prepare Android updates before public distribution

Without a persistent key, each build gets a temporary test signature. Android cannot install a differently signed APK over the previous one. Use the same dedicated sideload signing key for every public update and increment the Android version code.

1. For an existing installation, locate its original signing key. For a new distribution, generate one outside the checkout with a JDK. Keep an encrypted backup of the keystore and its password separately. This workflow expects one private key with the same password as the keystore.
2. In **Settings → Secrets and variables → Actions**, create repository secrets `ANDROID_KEYSTORE_BASE64` (the entire keystore encoded as one Base64 line) and `ANDROID_KEYSTORE_PASSWORD`. Protect the Base64 value like the private key. Never put either value in a commit, workflow input or log.
3. Only non-PR builds of `main` and `v*` tags use these secrets. Keep those refs protected. With just one secret set, signing fails. With neither, the workflow warns and keeps the temporary signature.
4. Before publishing, verify the signing certificate against the expected fingerprint and install the new APK over the previous build on a test device. Keep the signer consistent across releases.

Generate a key once, only for a new sideload distribution. The command prompts for the password.

```sh
keytool -genkeypair -keystore choreo-sideload.p12 -storetype PKCS12 -keyalg RSA -keysize 3072 -validity 10000 -alias choreo-sideload
```

For example, from a private shell with an authenticated GitHub CLI, pipe the encoded keystore directly to the repository secret. Enter the password interactively for the second command.

```sh
openssl base64 -A -in choreo-sideload.p12 | gh secret set ANDROID_KEYSTORE_BASE64 --repo MovGP0/RChoreoApp
gh secret set ANDROID_KEYSTORE_PASSWORD --repo MovGP0/RChoreoApp
apksigner verify --print-certs ChoreoApp-android.apk
```

## Publish the homepage and downloads

1. Review the revision on `main`. Check the workspace version in [Cargo.toml](../Cargo.toml), the Android package metadata and signing configuration. For a version release, match the tag to the workspace version before pushing the tag.
2. In repository **Settings → Pages**, set the source to **GitHub Actions**. Check any branch and approval rules for the `github-pages` environment. The deploy job requires `pages: write` and `id-token: write`.
3. Under **Actions → Publish website and downloads to GitHub Pages**, choose **Run workflow**. For a fresh build, leave all fields blank. To reuse tested files, select an existing release or a run ID as described below. Approve the environment if required.
4. Wait for **Deploy Pages** to succeed. Packaging checks desktop executable architectures, Android libraries, web assets and hashes. New builds also test responsive layouts, download links and browser startup.
5. Check the version and revision on the [homepage](https://movgp0.github.io/RChoreoApp/). Launch the editor, open the [practice ZIP](https://raw.githubusercontent.com/wiki/MovGP0/RChoreoApp/examples/Four-corners.zip) and verify playback through 0:04. Check the downloads against the published hashes.

### Update the homepage for a published release

Select `main` and enter an existing **release_tag** such as `v0.1.0-rc.1`. Leave the other inputs empty. The workflow verifies the published assets, packages them with the current website and displays the release tag and source revision. The APK retains its signature. Pages lists checksums for all seven files, even when the original release checksum list covered fewer downloads. GitHub Release assets stay unchanged.

### Publish the same files on Pages and in a prerelease

1. Find a successful **Build all targets** run triggered by a push to `main`. Copy the number after `/actions/runs/` in its URL. The original build artifacts must still be available.
2. Select `main` in the Pages workflow and enter that number in **source_run**. The workflow checks the run's repository, branch, event, workflow and success status. It checks out that exact commit, assembles the site and compares the checksums with the tested downloads.
3. To also create a public prerelease at that commit, enter an unused tag such as `v0.1.0-rc.1` in **prerelease_tag**. Leave the tag empty for a website-only deployment. The APK, EXEs and hashes are identical across both destinations. This avoids signing a second APK with another temporary key.
4. If GitHub denies automatic tag creation on an older commit, a maintainer can push the tag at the exact tested SHA. Cancel the redundant tag build before it publishes separately, then repeat with the same run ID and tag. The workflow rejects tags at any other commit and will not replace an existing release.
5. If the release succeeds and deployment fails, repeat with the same run ID and an empty tag.

### Public files

The published paths are relative to `https://movgp0.github.io/RChoreoApp/`.

| Path | Content |
| --- | --- |
| `app/` | Web editor |
| `downloads/ChoreoApp-windows-x64.exe` | Intel and AMD PCs |
| `downloads/ChoreoApp-windows-arm64.exe` | Windows on ARM |
| `downloads/ChoreoApp-android.apk` | Sideload APK |
| `downloads/rchoreo_desktop-linux-x64.zip` | Linux on Intel and AMD |
| `downloads/rchoreo_desktop-linux-arm64.zip` | Linux on ARM64 |
| `downloads/rchoreo_desktop-macos-x64.zip` | Intel Mac |
| `downloads/rchoreo_desktop-macos-arm64.zip` | Apple silicon Mac |
| `downloads/SHA256SUMS` | SHA-256 for all seven downloads |

## Preview or recover a build

To preview a successful build locally, download its individual artifacts into a clean folder using the run ID. Run these commands from the repository root in a POSIX shell with Python 3.11+ and the GitHub CLI. Use an empty output directory path that does not yet exist.

```sh
run=123456789
for name in rchoreo_desktop-windows-x64 rchoreo_desktop-windows-arm64 \
            rchoreo_desktop-linux-x64 rchoreo_desktop-linux-arm64 \
            rchoreo_desktop-macos-x64 rchoreo_desktop-macos-arm64 \
            rchoreo_android rchoreo_wasm-web
do
  gh run download "$run" --name "$name" --dir artifacts || exit 1
done
export GITHUB_SHA="$(gh run view "$run" --json headSha --jq .headSha)"
git rev-parse HEAD
# Check that the checkout matches GITHUB_SHA before assembling.
python3 scripts/package_site.py artifacts site
(cd site/downloads && sha256sum --check SHA256SUMS)
python3 -m http.server 8000 --bind 127.0.0.1 --directory site
```

Open [the preview](http://127.0.0.1:8000/). Use the same source revision because the homepage, icons and package version come from the checkout. Download each artifact separately to put the inner ZIPs and APK directly under `artifacts/`.

A failed build leaves the last deployment in place. To roll back a published site, manually run the Pages workflow on a known-good allowed tag containing this workflow, or revert the change on `main` and run the workflow again. A website rollback does not downgrade installed applications. Distribute a higher Android version code for a corrective update.

## Maintain the user guide

The [wiki](https://github.com/MovGP0/RChoreoApp/wiki) has its own Git history. Clone it beside the app with `git clone https://github.com/MovGP0/RChoreoApp.wiki.git`. Edit the Markdown and `_Sidebar.md` there, take screenshots from a release build using `examples/Four-corners.zip`, and keep images under `images/`. Review and push the wiki’s `master` branch separately. Verify the rendered pages and the sample download after publishing.
