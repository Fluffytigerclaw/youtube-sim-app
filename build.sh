#!/usr/bin/env bash
set -euxo pipefail
npm install --no-audit --no-fund
npx cap add android
python3 -m pip install --quiet pillow
python3 tools/patch_assets.py
M=android/app/src/main/AndroidManifest.xml
sed -i '0,/<activity/s//<activity android:screenOrientation="portrait"/' "$M"
RUN="${GITHUB_RUN_NUMBER:-1}"
sed -i "s/versionCode 1/versionCode ${RUN}/; s/versionName \"1.0\"/versionName \"1.0.${RUN}\"/" android/app/build.gradle
python3 - <<'PY'
p='android/app/build.gradle'
s=open(p).read()
sc="""    signingConfigs {
        debug {
            storeFile file("../../keystore/debug.keystore")
            storePassword "android"
            keyAlias "androiddebugkey"
            keyPassword "android"
        }
    }
"""
assert '    buildTypes {' in s
s=s.replace('    buildTypes {',sc+'    buildTypes {',1)
open(p,'w').write(s)
print("signing config patched")
PY
mkdir -p "$HOME/.android" && cp keystore/debug.keystore "$HOME/.android/debug.keystore"
npx cap sync android
cd android
chmod +x gradlew
./gradlew assembleDebug --no-daemon --stacktrace
