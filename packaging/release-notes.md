Glint 0.13.0 redesigns Settings, adds an optional Card style for Now Playing, cuts idle GPU usage on the open player to zero, updates RUNE, speeds up mouse-wheel scrolling, and reworks context menus, Home playback controls, and audio controls.

New:

- Settings now uses a matte dark palette with neutral dark cards, pill segmented selectors, and a cleaner sidebar layout.
- Now Playing keeps the classic open layout by default and adds an optional Card style in Settings -> Player and the Player appearance menu.
- Artist, album, and other users' playlist headers now have a dedicated Like button next to Play.
- Home uses a compact single-row playback control bar with a slim progress bar recessed along its top edge and a smaller cover.
- Progress bars now show a lighter buffered segment for downloaded audio ahead of the playhead and a hover timestamp tooltip that tracks the cursor across the entire hit area.
- The audio quality button now shows crisp LQ, SQ, and HQ badges instead of waveform bars, and the quality selector and Download all dialog use a simpler row list.
- Volume controls are slimmer, and the dock volume button opens a compact vertical capsule slider.
- The dislike button highlights in red when a track is disliked.
- Mouse-wheel scrolling is 1.4x faster across pages and lists.
- Context menus remove the redundant "Open" item, reorder actions to match Yandex Music, and add lyrics, track info, wave, and copy-link actions where appropriate.
- Tooltips, toast messages, error descriptions, and setting hints are rewritten in clearer language.

Fixed:

- Static Now Playing with background effects off no longer keeps GPU usage around 14%: the background renders as a static texture and the "My Wave by track" card stops animating when paused or unhovered.
- Play and Pause icons are centered inside every circular button and no longer drift or jitter when opening or closing the player.
- Fixed mini player window sizing and layout on Windows so the bar fills the frame properly.
- Fixed cover and backdrop blur flicker, white frame artifacts during window moves and resizes, and cover-over-text clipping during player transitions.
- The collapsed bottom dock hides its progress line until hover and recesses the line inside the rounded corners.
- Track titles on dark covers no longer dim when a track is active.
- Lyrics loading prioritizes Yandex Music and applies a 3-second timeout with a 10-minute cooldown to unreachable external lyrics hosts so playback and lyrics no longer stall without a VPN.
- Updated RUNE to the latest commit (`d869c611`) and moved autostart handling onto RUNE's login-item API.

Which file to download:

- Windows: `Glint-0.13.0-windows-x64-setup.exe` (installs for the current user, no administrator rights needed) or `Glint-0.13.0-windows-x64-portable.zip` (data stays next to the program while a `glint.portable` file sits next to `glint.exe`).
- macOS 11 and newer: `Glint-0.13.0-macos.dmg`. Open the image and drag Glint to Applications. The app is not signed with an Apple certificate, so on first launch right-click Glint, choose Open and confirm. If there is no Open button, allow it in System Settings -> Privacy & Security.
- Linux: `.AppImage` (run `chmod +x`, then the file), `.deb`, `.rpm` or `.tar.gz` with `install.sh`. You need a Vulkan driver and glibc 2.31 or newer.

The Windows installer and the AppImage update from inside the app: Settings -> About.

Signing in uses your Yandex account's token. The app never gets your password. Glint is not affiliated with Yandex. How to build it from source is in the README.
