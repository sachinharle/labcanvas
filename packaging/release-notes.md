## Downloads

| System | File |
|---|---|
| macOS, Apple Silicon (M1 and later) | `LabCanvas_*_aarch64.dmg` |
| macOS, Intel | `LabCanvas_*_x64.dmg` |
| Windows 10 and 11, x64 | `labcanvas_*_x64-setup.exe` (installer) or `labcanvas_*_x64_en-US.msi` |
| Linux, x86_64 | `labcanvas_*_amd64.deb` (Debian, Ubuntu) or `labcanvas_*_x86_64.AppImage` (most others) |
| Android 8.0 and later, 64-bit (preview) | `LabCanvas_*_android.apk` |

`SHA256SUMS.txt` lists each desktop file's SHA-256 checksum; the APK has its own `.sha256` file.

## These builds are not signed yet

LabCanvas doesn't have Apple or Windows signing certificates yet, so each system warns the first
time you open it:

- **macOS:** open the disk image and drag LabCanvas to Applications. The first time, right-click
  (or Control-click) LabCanvas in Applications and choose **Open**, then **Open** again. If macOS
  says the app is damaged, run `xattr -dr com.apple.quarantine /Applications/LabCanvas.app` in
  Terminal and open it again.
- **Windows:** if SmartScreen says it protected your PC, choose **More info**, then **Run anyway**.
- **Linux:** install the `.deb` with `sudo apt install ./labcanvas_*_amd64.deb`, or make the
  AppImage executable (`chmod +x labcanvas_*.AppImage`) and run it.
- **Android:** open the `.apk` on the device and allow installs from that source when Android
  asks. This preview uses the desktop layout, so tablets work best. If an earlier LabCanvas APK is
  installed and the new one won't install, uninstall the old one first (copy your figures off
  the device before you do).

Each desktop package also installs `labcanvas-cli`, the command-line and automation interface.
