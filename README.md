# YouTube Sim (Android app)

A YouTube + YouTube Studio simulation game. The game itself is `www/index.html`.

Every push to `main` builds a debug APK on GitHub Actions and attaches it to a new Release.
Install the APK from the latest release on your phone. Builds are signed with the same key,
so new versions update the old app and keep your save.

To change the game, edit `www/index.html` and push.

## In-app updates
After a build succeeds, the workflow publishes `latest.json` and the APK to the public
`youtube-sim-updates` repo. The app checks that feed, shows "Hey! There is an update.",
downloads the APK inside the app and opens the Android installer.
