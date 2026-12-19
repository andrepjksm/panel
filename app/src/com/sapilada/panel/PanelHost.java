package com.sapilada.panel;

import android.content.Context;
import android.view.View;
import android.webkit.WebChromeClient;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.Toast;

import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;

import javax.crypto.Cipher;
import javax.crypto.spec.GCMParameterSpec;
import javax.crypto.spec.SecretKeySpec;

public class PanelHost {

    private static byte[] deriveKey() {
        byte[] a = new byte[]{(byte)0x53,(byte)0x61,(byte)0x68,(byte)0x70,(byte)0x6f,(byte)0x65,(byte)0x2d,(byte)0x32,(byte)0x30,(byte)0x32,(byte)0x36,(byte)0x2d,(byte)0x50,(byte)0x61,(byte)0x6e,(byte)0x65};
        byte[] b = new byte[]{(byte)0x6c,(byte)0x2d,(byte)0x4b,(byte)0x65,(byte)0x79,(byte)0x2d,(byte)0x71,(byte)0x5a,(byte)0x78,(byte)0x39,(byte)0x2d,(byte)0x4d,(byte)0x70,(byte)0x38,(byte)0x77,(byte)0x72};
        byte[] k = new byte[32];
        for (int i = 0; i < 16; i++) {
            k[i] = (byte) (a[i] ^ b[i] ^ ((i * 7 + 13) & 0xff));
            k[i + 16] = (byte) (b[i] ^ a[(i + 5) % 16] ^ ((255 - i * 3) & 0xff));
        }
        return k;
    }

    private static String loadPanelHtml(Context ctx) {
        try {
            InputStream in = ctx.getAssets().open("panel.enc");
            ByteArrayOutputStream baos = new ByteArrayOutputStream();
            byte[] buf = new byte[8192];
            int n;
            while ((n = in.read(buf)) != -1) baos.write(buf, 0, n);
            in.close();
            byte[] blob = baos.toByteArray();
            if (blob.length < 15 || blob[0] != 'S' || blob[1] != 'P' || blob[2] != '1') return null;
            byte[] nonce = Arrays.copyOfRange(blob, 3, 15);
            byte[] ct = Arrays.copyOfRange(blob, 15, blob.length);
            Cipher c = Cipher.getInstance("AES/GCM/NoPadding");
            c.init(Cipher.DECRYPT_MODE, new SecretKeySpec(deriveKey(), "AES"), new GCMParameterSpec(128, nonce));
            byte[] plain = c.doFinal(ct);
            return new String(plain, StandardCharsets.UTF_8);
        } catch (Exception e) {
            return null;
        }
    }

    public static View create(final Context ctx) {
        String html = loadPanelHtml(ctx);
        if (html == null || html.isEmpty()) {
            Toast.makeText(ctx, "Gagal memuat panel.", Toast.LENGTH_LONG).show();
            return new View(ctx);
        }

        WebView web = new WebView(ctx);

        WebSettings s = web.getSettings();
        s.setJavaScriptEnabled(true);
        s.setDomStorageEnabled(true);
        s.setDatabaseEnabled(true);
        s.setLoadWithOverviewMode(true);
        s.setUseWideViewPort(true);
        s.setSupportZoom(false);
        s.setBuiltInZoomControls(false);
        s.setDisplayZoomControls(false);
        s.setAllowFileAccess(true);
        s.setAllowContentAccess(false);
        s.setAllowUniversalAccessFromFileURLs(true);
        s.setAllowFileAccessFromFileURLs(true);

        web.setWebViewClient(new WebViewClient() {
            @Override
            public boolean shouldOverrideUrlLoading(WebView view, String url) {
                if (url == null) return true;
                return !(url.startsWith("data:") || url.startsWith("file:///android_asset/"));
            }
            @Override
            @SuppressWarnings("deprecation")
            public void onReceivedError(WebView view, int errorCode, String description, String failingUrl) {
                Toast.makeText(ctx, "Gagal memuat: " + description, Toast.LENGTH_LONG).show();
            }
        });
        web.setWebChromeClient(new WebChromeClient());
        web.loadDataWithBaseURL("file:///android_asset/", html, "text/html", "UTF-8", null);
        return web;
    }
}
