#!/usr/bin/env bash
set -euxo pipefail
npm install --no-audit --no-fund
npx cap add android
python3 -m pip install --quiet pillow
python3 tools/patch_assets.py
M=android/app/src/main/AndroidManifest.xml
sed -i '0,/<activity/s//<activity android:screenOrientation="portrait"/' "$M"

# ---- in-app updater: native plugin that downloads the new APK and opens the Android installer
JAVA=android/app/src/main/java/com/youtubesim/game
mkdir -p "$JAVA"
cat > "$JAVA/MainActivity.java" <<'JAVAEOF'
package com.youtubesim.game;

import android.os.Bundle;
import com.getcapacitor.BridgeActivity;

public class MainActivity extends BridgeActivity {
    @Override
    public void onCreate(Bundle savedInstanceState) {
        registerPlugin(ApkInstaller.class);
        super.onCreate(savedInstanceState);
    }
}
JAVAEOF
cat > "$JAVA/ApkInstaller.java" <<'JAVAEOF'
package com.youtubesim.game;

import android.content.Intent;
import android.net.Uri;
import android.os.Build;
import android.provider.Settings;
import androidx.core.content.FileProvider;
import com.getcapacitor.JSObject;
import com.getcapacitor.Plugin;
import com.getcapacitor.PluginCall;
import com.getcapacitor.PluginMethod;
import com.getcapacitor.annotation.CapacitorPlugin;
import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.URL;

@CapacitorPlugin(name = "ApkInstaller")
public class ApkInstaller extends Plugin {

    @PluginMethod
    public void canInstall(PluginCall call) {
        JSObject r = new JSObject();
        boolean ok = Build.VERSION.SDK_INT < 26 || getContext().getPackageManager().canRequestPackageInstalls();
        r.put("allowed", ok);
        call.resolve(r);
    }

    @PluginMethod
    public void openSettings(PluginCall call) {
        Intent i = new Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:" + getContext().getPackageName()));
        i.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
        getContext().startActivity(i);
        call.resolve();
    }

    @PluginMethod
    public void install(final PluginCall call) {
        final String url = call.getString("url");
        if (url == null) {
            call.reject("no url");
            return;
        }
        new Thread(new Runnable() {
            @Override
            public void run() {
                try {
                    File dir = new File(getContext().getCacheDir(), "updates");
                    dir.mkdirs();
                    File f = new File(dir, "update.apk");
                    if (f.exists()) f.delete();
                    HttpURLConnection c = (HttpURLConnection) new URL(url).openConnection();
                    c.setConnectTimeout(15000);
                    c.setReadTimeout(30000);
                    c.setInstanceFollowRedirects(true);
                    c.connect();
                    if (c.getResponseCode() / 100 != 2) {
                        call.reject("HTTP " + c.getResponseCode());
                        return;
                    }
                    int total = c.getContentLength();
                    long done = 0;
                    int last = -1;
                    InputStream in = c.getInputStream();
                    FileOutputStream out = new FileOutputStream(f);
                    byte[] buf = new byte[65536];
                    int n;
                    while ((n = in.read(buf)) > 0) {
                        out.write(buf, 0, n);
                        done += n;
                        if (total > 0) {
                            int p = (int) (done * 100 / total);
                            if (p != last) {
                                last = p;
                                JSObject e = new JSObject();
                                e.put("percent", p);
                                notifyListeners("progress", e);
                            }
                        }
                    }
                    out.close();
                    in.close();
                    Uri uri = FileProvider.getUriForFile(getContext(), getContext().getPackageName() + ".fileprovider", f);
                    Intent i = new Intent(Intent.ACTION_VIEW);
                    i.setDataAndType(uri, "application/vnd.android.package-archive");
                    i.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_ACTIVITY_NEW_TASK);
                    getContext().startActivity(i);
                    call.resolve();
                } catch (Exception e) {
                    call.reject(String.valueOf(e.getMessage()));
                }
            }
        }).start();
    }
}
JAVAEOF
sed -i 's#</manifest>#    <uses-permission android:name="android.permission.REQUEST_INSTALL_PACKAGES" />\n</manifest>#' "$M"
RUN="${GITHUB_RUN_NUMBER:-1}"
VN=$(python3 -c "import json;print(json.load(open('changelog.json'))[0]['v'])")
sed -i "s/versionCode 1/versionCode ${RUN}/; s/versionName \"1.0\"/versionName \"${VN}\"/" android/app/build.gradle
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
sc+="""    lint {
        checkReleaseBuilds false
        abortOnError false
    }
"""
assert '    buildTypes {\n        release {' in s
s=s.replace('    buildTypes {\n        release {','    buildTypes {\n        release {\n            signingConfig signingConfigs.debug\n            debuggable false',1)
s=s.replace('    buildTypes {',sc+'    buildTypes {',1)
open(p,'w').write(s)
print("signing config patched")
PY
mkdir -p "$HOME/.android" && cp keystore/debug.keystore "$HOME/.android/debug.keystore"
npx cap sync android
cd android
chmod +x gradlew
./gradlew assembleRelease --no-daemon --stacktrace
