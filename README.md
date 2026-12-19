# Panel Sapilada APK (WebView biasa, panel.enc AES)

index.html dienkripsi AES-256-GCM -> assets/panel.enc. MainActivity.java decrypt di runtime dan WebView load data:text/html.

- Package: com.sapilada.panel
- Label: Panel Sapilada
- Signer: panel.keystore lewat Secrets (PANEL_KEYSTORE_B64 / PANEL_KS_PASS / PANEL_KEY_ALIAS)

Push ke GitHub -> Actions otomatis -> artifact PanelSapilada.
Update panel: ganti app/index.html lalu push.
