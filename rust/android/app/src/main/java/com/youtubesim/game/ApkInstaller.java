package com.youtubesim.game;

import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageInfo;
import android.net.Uri;
import android.os.Build;
import android.provider.Settings;
import androidx.core.content.FileProvider;
import java.io.*;
import java.net.HttpURLConnection;
import java.net.URL;
import java.security.MessageDigest;

/** Called from Rust over JNI. All state is static so Rust can poll it. */
public class ApkInstaller {
    private static volatile String fetched = null;
    private static volatile int progress = -1; // -1 idle, 0..99 downloading, 100 verifying, 101 ready, -2 error
    private static volatile String error = "";
    private static volatile long done = 0, total = 0;

    public static int versionCode(Context c) {
        try { PackageInfo p = c.getPackageManager().getPackageInfo(c.getPackageName(), 0);
            return Build.VERSION.SDK_INT >= 28 ? (int) p.getLongVersionCode() : p.versionCode; } catch (Exception e) { return 0; }
    }
    public static String versionName(Context c) {
        try { return c.getPackageManager().getPackageInfo(c.getPackageName(), 0).versionName; } catch (Exception e) { return ""; }
    }
    public static boolean canInstall(Context c) {
        return Build.VERSION.SDK_INT < 26 || c.getPackageManager().canRequestPackageInstalls();
    }
    public static void openSettings(Context c) {
        Intent i = new Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:" + c.getPackageName()));
        i.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
        c.startActivity(i);
    }
    public static String fetched() { return fetched; }
    public static int progress() { return progress; }
    public static String error() { return error; }
    public static long done() { return done; }
    public static long total() { return total; }

    /** Download a small text file (the update feed) on a background thread. Result "ERR" on failure. */
    public static void fetchAsync(final String url) {
        fetched = null;
        new Thread(new Runnable() { public void run() {
            try {
                HttpURLConnection c = (HttpURLConnection) new URL(url).openConnection();
                c.setConnectTimeout(9000); c.setReadTimeout(9000); c.setUseCaches(false);
                if (c.getResponseCode() / 100 != 2) { fetched = "ERR"; return; }
                ByteArrayOutputStream o = new ByteArrayOutputStream(); InputStream in = c.getInputStream();
                byte[] b = new byte[8192]; int n; while ((n = in.read(b)) > 0) o.write(b, 0, n);
                fetched = o.toString("UTF-8");
            } catch (Exception e) { fetched = "ERR"; }
        } }).start();
    }

    /** Download the APK with up to 3 attempts, resume-free, then verify sha256 if given. */
    public static void download(final Context c, final String url, final String sha) {
        progress = 0; error = ""; done = 0; total = 0;
        new Thread(new Runnable() { public void run() {
            File dir = new File(c.getCacheDir(), "updates"); dir.mkdirs();
            File f = new File(dir, "update.apk");
            for (int attempt = 1; attempt <= 3; attempt++) {
                try {
                    if (f.exists()) f.delete();
                    HttpURLConnection h = (HttpURLConnection) new URL(url).openConnection();
                    h.setConnectTimeout(15000); h.setReadTimeout(30000); h.setInstanceFollowRedirects(true);
                    if (h.getResponseCode() / 100 != 2) throw new IOException("HTTP " + h.getResponseCode());
                    total = h.getContentLength(); done = 0;
                    InputStream in = h.getInputStream(); FileOutputStream out = new FileOutputStream(f);
                    byte[] b = new byte[65536]; int n;
                    while ((n = in.read(b)) > 0) { out.write(b, 0, n); done += n; if (total > 0) progress = (int) Math.min(99, done * 100 / total); }
                    out.close(); in.close();
                    progress = 100;
                    if (sha != null && sha.length() == 64) {
                        MessageDigest md = MessageDigest.getInstance("SHA-256"); InputStream is = new FileInputStream(f);
                        byte[] bb = new byte[65536]; int k; while ((k = is.read(bb)) > 0) md.update(bb, 0, k); is.close();
                        StringBuilder sb = new StringBuilder(); for (byte x : md.digest()) sb.append(String.format("%02x", x));
                        if (!sb.toString().equalsIgnoreCase(sha)) throw new IOException("Checksum mismatch");
                    }
                    progress = 101; return;
                } catch (Exception e) {
                    error = String.valueOf(e.getMessage());
                    if (attempt == 3) { progress = -2; return; }
                    try { Thread.sleep(1500L * attempt); } catch (Exception ignored) {}
                }
            }
        } }).start();
    }

    public static void install(Context c) {
        File f = new File(new File(c.getCacheDir(), "updates"), "update.apk");
        Uri uri = FileProvider.getUriForFile(c, c.getPackageName() + ".fileprovider", f);
        Intent i = new Intent(Intent.ACTION_VIEW);
        i.setDataAndType(uri, "application/vnd.android.package-archive");
        i.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_ACTIVITY_NEW_TASK);
        c.startActivity(i);
    }
}
