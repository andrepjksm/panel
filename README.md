# Panel Sapilada APK (native Rust + dex acak)

Panel sapilada dienkripsi AES-256-GCM -> assets/panel.enc, didekripsi Rust, dex R8 acak, JNI via mapping.

- Package: com.sapilada.panel
- Label: Panel Sapilada
- Signer: panel.keystore lewat Secrets (PANEL_KEYSTORE_B64 / PANEL_KS_PASS / PANEL_KEY_ALIAS)

Push ke GitHub -> Actions otomatis (atau workflow_dispatch) -> artifact PanelSapilada.
Update panel: ganti app/index.html lalu push.
Secrets wajib: repo Settings > Secrets and variables > Actions.
